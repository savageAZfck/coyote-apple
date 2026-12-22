#include "airoha_dev_change_mtu_shim.h"
static int airoha_dev_change_mtu(struct net_device *netdev, int mtu)
{
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	struct airoha_gdm_port *port = dev->port;

	WRITE_ONCE(netdev->mtu, mtu);
	if (port->users)
		airoha_set_port_mtu(dev->eth, port);

	return 0;
}