#include "axi_chan_resume_shim.h"
static inline void axi_chan_resume(struct axi_dma_chan *chan)
{
	u64 val;

	if (chan->chip->dw->hdata->nr_channels >= DMAC_CHAN_16) {
		val = axi_dma_ioread64(chan->chip, DMAC_CHSUSPREG);
		if (chan->id >= DMAC_CHAN_16) {
			val &= ~((u64)(BIT(chan->id) >> DMAC_CHAN_16)
				<< (DMAC_CHAN_SUSP2_SHIFT + DMAC_CHAN_BLOCK_SHIFT));
			val |=  ((u64)(BIT(chan->id) >> DMAC_CHAN_16)
				<< (DMAC_CHAN_SUSP2_WE_SHIFT + DMAC_CHAN_BLOCK_SHIFT));
		} else {
			val &= ~(BIT(chan->id) << DMAC_CHAN_SUSP2_SHIFT);
			val |=  (BIT(chan->id) << DMAC_CHAN_SUSP2_WE_SHIFT);
		}
			axi_dma_iowrite64(chan->chip, DMAC_CHSUSPREG, val);
	} else {
		if (chan->chip->dw->hdata->reg_map_8_channels) {
			val = axi_dma_ioread32(chan->chip, DMAC_CHEN);
			val &= ~(BIT(chan->id) << DMAC_CHAN_SUSP_SHIFT);
			val |=  (BIT(chan->id) << DMAC_CHAN_SUSP_WE_SHIFT);
			axi_dma_iowrite32(chan->chip, DMAC_CHEN, (u32)val);
		} else {
			val = axi_dma_ioread32(chan->chip, DMAC_CHSUSPREG);
			val &= ~(BIT(chan->id) << DMAC_CHAN_SUSP2_SHIFT);
			val |=  (BIT(chan->id) << DMAC_CHAN_SUSP2_WE_SHIFT);
			axi_dma_iowrite32(chan->chip, DMAC_CHSUSPREG, (u32)val);
		}
	}

	chan->is_paused = false;
}