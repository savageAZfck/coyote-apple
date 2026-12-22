#include "wx_cache_ring_vmdq_shim.h"
static bool wx_cache_ring_vmdq(struct wx *wx)
{
	struct wx_ring_feature *vmdq = &wx->ring_feature[RING_F_VMDQ];
	struct wx_ring_feature *rss = &wx->ring_feature[RING_F_RSS];
	u16 reg_idx;
	int i;

	/* only proceed if VMDq is enabled */
	if (!test_bit(WX_FLAG_VMDQ_ENABLED, wx->flags))
		return false;

	if (test_bit(WX_FLAG_MULTI_64_FUNC, wx->flags)) {
		/* start at VMDq register offset for SR-IOV enabled setups */
		reg_idx = vmdq->offset * __ALIGN_MASK(1, ~vmdq->mask);
		for (i = 0; i < wx->num_rx_queues; i++, reg_idx++) {
			/* If we are greater than indices move to next pool */
			if ((reg_idx & ~vmdq->mask) >= rss->indices)
				reg_idx = __ALIGN_MASK(reg_idx, ~vmdq->mask);
			wx->rx_ring[i]->reg_idx = reg_idx;
		}
		reg_idx = vmdq->offset * __ALIGN_MASK(1, ~vmdq->mask);
		for (i = 0; i < wx->num_tx_queues; i++, reg_idx++) {
			/* If we are greater than indices move to next pool */
			if ((reg_idx & rss->mask) >= rss->indices)
				reg_idx = __ALIGN_MASK(reg_idx, ~vmdq->mask);
			wx->tx_ring[i]->reg_idx = reg_idx;
		}
	} else {
		/* start at VMDq register offset for SR-IOV enabled setups */
		reg_idx = vmdq->offset;
		for (i = 0; i < wx->num_rx_queues; i++)
			/* If we are greater than indices move to next pool */
			wx->rx_ring[i]->reg_idx = reg_idx + i;

		reg_idx = vmdq->offset;
		for (i = 0; i < wx->num_tx_queues; i++)
			/* If we are greater than indices move to next pool */
			wx->tx_ring[i]->reg_idx = reg_idx + i;
	}

	return true;
}