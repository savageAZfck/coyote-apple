#include "airoha_alloc_gdm_device_shim.h"
static int airoha_alloc_gdm_device(struct airoha_eth *eth,
				   struct airoha_gdm_port *port,
				   int nbq, struct device_node *np)
{
	struct net_device *netdev;
	struct airoha_gdm_dev *dev;
	u8 index;
	int err;

	netdev = devm_alloc_etherdev_mqs(eth->dev, sizeof(*dev),
					 AIROHA_NUM_NETDEV_TX_RINGS,
					 AIROHA_NUM_RX_RING);
	if (!netdev) {
		dev_err(eth->dev, "alloc_etherdev failed\n");
		return -ENOMEM;
	}

	netdev->netdev_ops = &airoha_netdev_ops;
	netdev->ethtool_ops = &airoha_ethtool_ops;
	netdev->max_mtu = AIROHA_MAX_MTU;
	netdev->watchdog_timeo = 5 * HZ;
	netdev->hw_features = NETIF_F_IP_CSUM | NETIF_F_RXCSUM | NETIF_F_TSO6 |
			      NETIF_F_IPV6_CSUM | NETIF_F_SG | NETIF_F_TSO |
			      NETIF_F_HW_TC;
	netdev->features |= netdev->hw_features;
	netdev->vlan_features = netdev->hw_features;
	SET_NETDEV_DEV(netdev, eth->dev);

	/* reserve hw queues for HTB offloading */
	err = netif_set_real_num_tx_queues(netdev, AIROHA_NUM_TX_RING);
	if (err)
		return err;

	err = of_get_ethdev_address(np, netdev);
	if (err) {
		if (err == -EPROBE_DEFER)
			return err;

		eth_hw_addr_random(netdev);
		dev_info(eth->dev, "generated random MAC address %pM\n",
			 netdev->dev_addr);
	}

	/* Allowed nbq for EN7581 on GDM3 port are 4 and 5 for PCIE0
	 * and PCIE1 respectively.
	 */
	index = nbq;
	if (index && airoha_is_7581(eth) && port->id == AIROHA_GDM3_IDX)
		index -= 4;

	if (index >= ARRAY_SIZE(port->devs) || port->devs[index]) {
		dev_err(eth->dev, "invalid nbq id: %d\n", nbq);
		return -EINVAL;
	}

	netdev->dev.of_node = of_node_get(np);
	dev = netdev_priv(netdev);
	u64_stats_init(&dev->stats.syncp);
	dev->port = port;
	dev->eth = eth;
	dev->nbq = nbq;
	port->devs[index] = dev;

	return 0;
}