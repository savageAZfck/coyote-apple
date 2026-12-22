#include "dma_chan_pause_shim.h"
static int dma_chan_pause(struct dma_chan *dchan)
{
	struct axi_dma_chan *chan = dchan_to_axi_dma_chan(dchan);
	unsigned long flags;
	unsigned int timeout = 20; /* timeout iterations */
	u64 val;

	spin_lock_irqsave(&chan->vc.lock, flags);

	if (chan->chip->dw->hdata->nr_channels >= DMAC_CHAN_16) {
		val = axi_dma_ioread64(chan->chip, DMAC_CHSUSPREG);
		if (chan->id >= DMAC_CHAN_16) {
			val |= (u64)(BIT(chan->id) >> DMAC_CHAN_16)
				<< (DMAC_CHAN_SUSP2_SHIFT + DMAC_CHAN_BLOCK_SHIFT) |
				(u64)(BIT(chan->id) >> DMAC_CHAN_16)
				<< (DMAC_CHAN_SUSP2_WE_SHIFT + DMAC_CHAN_BLOCK_SHIFT);
		} else {
			val |= BIT(chan->id) << DMAC_CHAN_SUSP2_SHIFT |
			       BIT(chan->id) << DMAC_CHAN_SUSP2_WE_SHIFT;
			}
			axi_dma_iowrite64(chan->chip, DMAC_CHSUSPREG, val);
	} else {
		if (chan->chip->dw->hdata->reg_map_8_channels) {
			val = axi_dma_ioread32(chan->chip, DMAC_CHEN);
			val |= BIT(chan->id) << DMAC_CHAN_SUSP_SHIFT |
			BIT(chan->id) << DMAC_CHAN_SUSP_WE_SHIFT;
			axi_dma_iowrite32(chan->chip, DMAC_CHEN, (u32)val);
		} else {
			val = axi_dma_ioread32(chan->chip, DMAC_CHSUSPREG);
			val |= BIT(chan->id) << DMAC_CHAN_SUSP2_SHIFT |
			BIT(chan->id) << DMAC_CHAN_SUSP2_WE_SHIFT;
			axi_dma_iowrite32(chan->chip, DMAC_CHSUSPREG, (u32)val);
		}
	}

	do  {
		if (axi_chan_irq_read(chan) & DWAXIDMAC_IRQ_SUSPENDED)
			break;

		udelay(2);
	} while (--timeout);

	axi_chan_irq_clear(chan, DWAXIDMAC_IRQ_SUSPENDED);

	chan->is_paused = true;

	spin_unlock_irqrestore(&chan->vc.lock, flags);

	return timeout ? 0 : -EAGAIN;
}