#include "airoha_set_macaddr_shim.h"
static int airoha_set_macaddr(struct airoha_gdm_dev *dev, const u8 *addr)
{
	u8 ref_addr[ETH_ALEN] __aligned(2);
	struct airoha_eth *eth = dev->eth;
	u32 reg, val, lmin, lmax;
	int i;

	eth_zero_addr(ref_addr);
	lmin = (addr[3] << 16) | (addr[4] << 8) | addr[5];
	lmax = lmin;

	for (i = 0; i < ARRAY_SIZE(eth->ports); i++) {
		struct airoha_gdm_port *port = eth->ports[i];
		int j;

		if (!port)
			continue;

		for (j = 0; j < ARRAY_SIZE(port->devs); j++) {
			struct airoha_gdm_dev *iter_dev;
			struct net_device *netdev;

			iter_dev = port->devs[j];
			if (!iter_dev || iter_dev == dev)
				continue;

			if (airoha_is_lan_gdm_dev(iter_dev) !=
			    airoha_is_lan_gdm_dev(dev))
				continue;

			netdev = netdev_from_priv(iter_dev);
			if (netdev->reg_state != NETREG_REGISTERED)
				continue;

			ether_addr_copy(ref_addr, netdev->dev_addr);
			val = (netdev->dev_addr[3] << 16) |
			      (netdev->dev_addr[4] << 8) | netdev->dev_addr[5];
			if (val < lmin)
				lmin = val;
			if (val > lmax)
				lmax = val;
		}
	}

	if (!is_zero_ether_addr(ref_addr) && memcmp(ref_addr, addr, 3)) {
		/* According to the HW design, hw mac address MSBs must be
		 * the same for each net_device with the same LAN/WAN
		 * configuration.
		 */
		struct net_device *netdev = netdev_from_priv(dev);

		dev_warn(eth->dev,
			 "%s: wrong mac addr, MSBs must be %02x:%02x:%02x\n",
			 netdev->name, ref_addr[0], ref_addr[1],
			 ref_addr[2]);
		dev_warn(eth->dev, "FE hw forwarding won't work properly\n");

		return -EINVAL;
	}

	reg = airoha_is_lan_gdm_dev(dev) ? REG_FE_LAN_MAC_H : REG_FE_WAN_MAC_H;
	val = (addr[0] << 16) | (addr[1] << 8) | addr[2];
	airoha_fe_wr(eth, reg, val);

	airoha_fe_wr(eth, REG_FE_MAC_LMIN(reg), lmin);
	airoha_fe_wr(eth, REG_FE_MAC_LMAX(reg), lmax);

	airoha_ppe_init_upd_mem(dev, addr);

	return 0;
}