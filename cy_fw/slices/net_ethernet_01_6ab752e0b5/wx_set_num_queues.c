#include "wx_set_num_queues_shim.h"
static void wx_set_num_queues(struct wx *wx)
{
	/* Start with base case */
	wx->num_rx_queues = 1;
	wx->num_tx_queues = 1;
	wx->queues_per_pool = 1;

	if (wx_set_vmdq_queues(wx))
		return;

	wx_set_rss_queues(wx);
}