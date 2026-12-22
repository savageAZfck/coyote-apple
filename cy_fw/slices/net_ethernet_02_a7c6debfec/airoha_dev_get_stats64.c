#include "airoha_dev_get_stats64_shim.h"
static void airoha_dev_get_stats64(struct net_device *netdev,
				   struct rtnl_link_stats64 *storage)
{
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	unsigned int start;

	airoha_update_hw_stats(dev);
	do {
		start = u64_stats_fetch_begin(&dev->stats.syncp);
		storage->rx_packets = dev->stats.rx_ok_pkts;
		storage->tx_packets = dev->stats.tx_ok_pkts;
		storage->rx_bytes = dev->stats.rx_ok_bytes;
		storage->tx_bytes = dev->stats.tx_ok_bytes;
		storage->multicast = dev->stats.rx_multicast;
		storage->rx_errors = dev->stats.rx_errors;
		storage->rx_dropped = dev->stats.rx_drops;
		storage->tx_dropped = dev->stats.tx_drops;
		storage->rx_crc_errors = dev->stats.rx_crc_error;
		storage->rx_over_errors = dev->stats.rx_over_errors;
	} while (u64_stats_fetch_retry(&dev->stats.syncp, start));
}