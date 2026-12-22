#include "airoha_ethtool_get_mac_stats_shim.h"
static void airoha_ethtool_get_mac_stats(struct net_device *netdev,
					 struct ethtool_eth_mac_stats *stats)
{
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	unsigned int start;

	airoha_update_hw_stats(dev);
	do {
		start = u64_stats_fetch_begin(&dev->stats.syncp);
		stats->FramesTransmittedOK = dev->stats.tx_ok_pkts;
		stats->OctetsTransmittedOK = dev->stats.tx_ok_bytes;
		stats->MulticastFramesXmittedOK = dev->stats.tx_multicast;
		stats->BroadcastFramesXmittedOK = dev->stats.tx_broadcast;
		stats->FramesReceivedOK = dev->stats.rx_ok_pkts;
		stats->OctetsReceivedOK = dev->stats.rx_ok_bytes;
		stats->BroadcastFramesReceivedOK = dev->stats.rx_broadcast;
	} while (u64_stats_fetch_retry(&dev->stats.syncp, start));
}