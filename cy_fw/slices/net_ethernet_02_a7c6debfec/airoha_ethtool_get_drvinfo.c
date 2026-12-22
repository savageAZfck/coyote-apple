#include "airoha_ethtool_get_drvinfo_shim.h"
static void airoha_ethtool_get_drvinfo(struct net_device *netdev,
				       struct ethtool_drvinfo *info)
{
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	struct airoha_eth *eth = dev->eth;

	strscpy(info->driver, eth->dev->driver->name, sizeof(info->driver));
	strscpy(info->bus_info, dev_name(eth->dev), sizeof(info->bus_info));
}