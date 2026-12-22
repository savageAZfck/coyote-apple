#include "airoha_dev_init_shim.h"
static int airoha_dev_init(struct net_device *netdev)
{
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	struct airoha_gdm_port *port = dev->port;

	switch (port->id) {
	case AIROHA_GDM3_IDX:
	case AIROHA_GDM4_IDX:
		if (airoha_get_wan_gdm_dev(dev->eth))
			break;
		fallthrough;
	case AIROHA_GDM2_IDX:
		/* GDM2 is always used as wan */
		dev->flags |= AIROHA_PRIV_F_WAN;
		break;
	default:
		break;
	}

	airoha_dev_set_qdma(dev);
	airoha_set_macaddr(dev, netdev->dev_addr);

	if (!airoha_is_lan_gdm_dev(dev) &&
	    (port->id == AIROHA_GDM3_IDX || port->id == AIROHA_GDM4_IDX)) {
		int err;

		err = airoha_enable_gdm2_loopback(dev);
		if (err)
			return err;
	}

	return 0;
}