#include "rz_dmac_calculate_residue_bytes_in_vd_shim.h"
static u32 rz_dmac_calculate_residue_bytes_in_vd(struct rz_dmac_chan *channel, u32 crla)
{
	struct rz_lmdesc *lmdesc = channel->lmdesc.head;
	struct dma_chan *chan = &channel->vc.chan;
	struct rz_dmac *dmac = to_rz_dmac(chan->device);
	u32 residue = 0, i = 0;

	while (lmdesc->nxla != crla) {
		lmdesc = rz_dmac_get_next_lmdesc(channel->lmdesc.base, lmdesc);
		if (++i >= DMAC_NR_LMDESC)
			return 0;
	}

	/* Calculate residue from next lmdesc to end of virtual desc */
	while (lmdesc->chcfg & CHCFG_DEM) {
		residue += lmdesc->tb;
		lmdesc = rz_dmac_get_next_lmdesc(channel->lmdesc.base, lmdesc);
	}

	dev_dbg(dmac->dev, "%s: VD residue is %u\n", __func__, residue);

	return residue;
}