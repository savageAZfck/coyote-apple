#include "airoha_dev_set_macaddr_shim.h"
static int airoha_dev_set_macaddr(struct net_device *netdev, void *p)
{
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	struct sockaddr *addr = p;
	int err;

	err = eth_prepare_mac_addr_change(netdev, p);
	if (err)
		return err;

	err = airoha_set_macaddr(dev, addr->sa_data);
	if (err)
		return err;

	eth_commit_mac_addr_change(netdev, p);

	return 0;
}