#include "wx_process_skb_fields_shim.h"
static void wx_process_skb_fields(struct wx_ring *rx_ring,
				  union wx_rx_desc *rx_desc,
				  struct sk_buff *skb)
{
	struct wx *wx = netdev_priv(rx_ring->netdev);

	if (test_bit(WX_FLAG_RSC_CAPABLE, wx->flags))
		wx_update_rsc_stats(rx_ring, skb);

	wx_rx_hash(rx_ring, rx_desc, skb);
	wx_rx_checksum(rx_ring, rx_desc, skb);

	if (unlikely(test_bit(WX_FLAG_RX_HWTSTAMP_ENABLED, wx->flags)) &&
	    unlikely(wx_test_staterr(rx_desc, WX_RXD_STAT_TS))) {
		wx_ptp_rx_hwtstamp(rx_ring->q_vector->wx, skb);
		rx_ring->last_rx_timestamp = jiffies;
	}

	wx_rx_vlan(rx_ring, rx_desc, skb);
	skb_record_rx_queue(skb, rx_ring->queue_index);
	skb->protocol = eth_type_trans(skb, rx_ring->netdev);
}