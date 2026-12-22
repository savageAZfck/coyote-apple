#include "wx_init_interrupt_scheme_shim.h"
int wx_init_interrupt_scheme(struct wx *wx)
{
	int ret;

	/* Number of supported queues */
	if (wx->pdev->is_virtfn) {
		if (wx->set_num_queues)
			wx->set_num_queues(wx);
	} else {
		wx_set_num_queues(wx);
	}

	/* Set interrupt mode */
	ret = wx_set_interrupt_capability(wx);
	if (ret) {
		wx_err(wx, "Allocate irq vectors for failed.\n");
		return ret;
	}

	/* Allocate memory for queues */
	ret = wx_alloc_q_vectors(wx);
	if (ret) {
		wx_err(wx, "Unable to allocate memory for queue vectors.\n");
		wx_reset_interrupt_capability(wx);
		return ret;
	}

	wx_cache_ring_rss(wx);

	set_bit(WX_STATE_DOWN, wx->state);

	return 0;
}