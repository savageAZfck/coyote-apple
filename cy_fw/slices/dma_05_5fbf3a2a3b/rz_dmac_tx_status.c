#include "rz_dmac_tx_status_shim.h"
static enum dma_status rz_dmac_tx_status(struct dma_chan *chan,
					 dma_cookie_t cookie,
					 struct dma_tx_state *txstate)
{
	struct rz_dmac_chan *channel = to_rz_dmac_chan(chan);
	enum dma_status status;
	u32 residue;

	status = dma_cookie_status(chan, cookie, txstate);
	if (status == DMA_COMPLETE || !txstate)
		return status;

	scoped_guard(spinlock_irqsave, &channel->vc.lock) {
		u32 val;

		residue = rz_dmac_chan_get_residue(channel, cookie);

		val = rz_dmac_ch_readl(channel, CHSTAT, 1);
		if (val & CHSTAT_SUS)
			status = DMA_PAUSED;
	}

	/* if there's no residue and no paused, the cookie is complete */
	if (!residue && status != DMA_PAUSED)
		return DMA_COMPLETE;

	dma_set_residue(txstate, residue);

	return status;
}