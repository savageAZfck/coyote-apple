#include "airoha_set_port_mtu_shim.h"
static void airoha_set_port_mtu(struct airoha_eth *eth,
				struct airoha_gdm_port *port)
{
	u32 len = 0;
	int i;

	for (i = 0; i < ARRAY_SIZE(port->devs); i++) {
		struct airoha_gdm_dev *dev = port->devs[i];
		struct net_device *netdev;

		if (!dev)
			continue;

		netdev = netdev_from_priv(dev);
		if (netif_running(netdev))
			len = max_t(u32, len, netdev->mtu);
	}
	len += ETH_HLEN + ETH_FCS_LEN;

	airoha_fe_rmw(eth, REG_GDM_LEN_CFG(port->id),
		      GDM_LONG_LEN_MASK,
		      FIELD_PREP(GDM_LONG_LEN_MASK, len));
}