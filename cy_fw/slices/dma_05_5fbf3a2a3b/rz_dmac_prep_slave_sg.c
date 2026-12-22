#include "rz_dmac_prep_slave_sg_shim.h"
static struct dma_async_tx_descriptor *
rz_dmac_prep_slave_sg(struct dma_chan *chan, struct scatterlist *sgl,
		      unsigned int sg_len,
		      enum dma_transfer_direction direction,
		      unsigned long flags, void *context)
{
	struct rz_dmac_chan *channel = to_rz_dmac_chan(chan);
	struct rz_dmac_desc *desc;
	struct scatterlist *sg;
	int dma_length = 0;
	int i = 0;

	scoped_guard(spinlock_irqsave, &channel->vc.lock) {
		if (list_empty(&channel->ld_free))
			return NULL;

		desc = list_first_entry(&channel->ld_free, struct rz_dmac_desc, node);

		for_each_sg(sgl, sg, sg_len, i)
			dma_length += sg_dma_len(sg);

		desc->type = RZ_DMAC_DESC_SLAVE_SG;
		desc->sg = sgl;
		desc->sgcount = sg_len;
		desc->len = dma_length;
		desc->direction = direction;

		if (direction == DMA_DEV_TO_MEM)
			desc->src = channel->src_per_address;
		else
			desc->dest = channel->dst_per_address;

		list_move_tail(channel->ld_free.next, &channel->ld_queue);
	}

	return vchan_tx_prep(&channel->vc, &desc->vd, flags);
}