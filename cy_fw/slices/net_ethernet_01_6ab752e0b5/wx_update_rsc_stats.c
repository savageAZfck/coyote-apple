#include "wx_update_rsc_stats_shim.h"
static void wx_update_rsc_stats(struct wx_ring *rx_ring,
				struct sk_buff *skb)
{
	/* if append_cnt is 0 then frame is not RSC */
	if (!WX_CB(skb)->append_cnt)
		return;

	rx_ring->rx_stats.rsc_count += WX_CB(skb)->append_cnt;
	rx_ring->rx_stats.rsc_flush++;

	wx_set_rsc_gso_size(rx_ring, skb);

	/* gso_size is computed using append_cnt so always clear it last */
	WX_CB(skb)->append_cnt = 0;
}