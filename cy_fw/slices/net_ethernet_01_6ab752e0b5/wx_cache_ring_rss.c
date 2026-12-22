#include "wx_cache_ring_rss_shim.h"
static void wx_cache_ring_rss(struct wx *wx)
{
	u16 i;

	if (wx_cache_ring_vmdq(wx))
		return;

	for (i = 0; i < wx->num_rx_queues; i++)
		wx->rx_ring[i]->reg_idx = i;

	for (i = 0; i < wx->num_tx_queues; i++)
		wx->tx_ring[i]->reg_idx = i;
}