#include "rz_dmac_prep_dma_memcpy_shim.h"
static struct dma_async_tx_descriptor *
rz_dmac_prep_dma_memcpy(struct dma_chan *chan, dma_addr_t dest, dma_addr_t src,
			size_t len, unsigned long flags)
{
	struct rz_dmac_chan *channel = to_rz_dmac_chan(chan);
	struct rz_dmac *dmac = to_rz_dmac(chan->device);
	struct rz_dmac_desc *desc;

	dev_dbg(dmac->dev, "%s channel: %d src=0x%pad dst=0x%pad len=%zu\n",
		__func__, channel->index, &src, &dest, len);

	scoped_guard(spinlock_irqsave, &channel->vc.lock) {
		if (list_empty(&channel->ld_free))
			return NULL;

		desc = list_first_entry(&channel->ld_free, struct rz_dmac_desc, node);

		desc->type = RZ_DMAC_DESC_MEMCPY;
		desc->src = src;
		desc->dest = dest;
		desc->len = len;
		desc->direction = DMA_MEM_TO_MEM;

		list_move_tail(channel->ld_free.next, &channel->ld_queue);
	}

	return vchan_tx_prep(&channel->vc, &desc->vd, flags);
}