#include "axi_chan_is_hw_enable_shim.h"
static inline bool axi_chan_is_hw_enable(struct axi_dma_chan *chan)
{
	u64 val;

	if (chan->chip->dw->hdata->nr_channels >= DMAC_CHAN_16)
		val = axi_dma_ioread64(chan->chip, DMAC_CHEN);
	else
		val = axi_dma_ioread32(chan->chip, DMAC_CHEN);

	if (chan->id >= DMAC_CHAN_16)
		return !!(val & ((u64)(BIT(chan->id) >> DMAC_CHAN_16) << DMAC_CHAN_BLOCK_SHIFT));
	else
		return !!(val & (BIT(chan->id) << DMAC_CHAN_EN_SHIFT));
}