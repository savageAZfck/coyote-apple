#include "wx_set_vmdq_queues_shim.h"
static bool wx_set_vmdq_queues(struct wx *wx)
{
	u16 vmdq_i = wx->ring_feature[RING_F_VMDQ].limit;
	u16 rss_i = wx->ring_feature[RING_F_RSS].limit;
	u16 rss_m = WX_RSS_DISABLED_MASK;
	u16 vmdq_m = 0;

	/* only proceed if VMDq is enabled */
	if (!test_bit(WX_FLAG_VMDQ_ENABLED, wx->flags))
		return false;
	/* Add starting offset to total pool count */
	vmdq_i += wx->ring_feature[RING_F_VMDQ].offset;

	if (test_bit(WX_FLAG_MULTI_64_FUNC, wx->flags)) {
		/* double check we are limited to maximum pools */
		vmdq_i = min_t(u16, 64, vmdq_i);

		/* 64 pool mode with 2 queues per pool, or
		 * 16/32/64 pool mode with 1 queue per pool
		 */
		if (vmdq_i > 32 || rss_i < 4) {
			vmdq_m = WX_VMDQ_2Q_MASK;
			rss_m = WX_RSS_2Q_MASK;
			rss_i = min_t(u16, rss_i, 2);
		/* 32 pool mode with 4 queues per pool */
		} else {
			vmdq_m = WX_VMDQ_4Q_MASK;
			rss_m = WX_RSS_4Q_MASK;
			rss_i = 4;
		}
	} else {
		/* double check we are limited to maximum pools */
		vmdq_i = min_t(u16, 8, vmdq_i);

		/* when VMDQ on, disable RSS */
		rss_i = 1;
	}

	/* remove the starting offset from the pool count */
	vmdq_i -= wx->ring_feature[RING_F_VMDQ].offset;

	/* save features for later use */
	wx->ring_feature[RING_F_VMDQ].indices = vmdq_i;
	wx->ring_feature[RING_F_VMDQ].mask = vmdq_m;

	/* limit RSS based on user input and save for later use */
	wx->ring_feature[RING_F_RSS].indices = rss_i;
	wx->ring_feature[RING_F_RSS].mask = rss_m;

	wx->queues_per_pool = rss_i;/*maybe same to num_rx_queues_per_pool*/
	wx->num_rx_pools = vmdq_i;
	wx->num_rx_queues_per_pool = rss_i;

	wx->num_rx_queues = vmdq_i * rss_i;
	wx->num_tx_queues = vmdq_i * rss_i;

	return true;
}