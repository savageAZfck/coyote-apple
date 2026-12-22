#include "tegra_dma_xfer_complete_shim.h"
static void tegra_dma_xfer_complete(struct tegra_dma_channel *tdc)
{
	vchan_cookie_complete(&tdc->dma_desc->vd);

	tegra_dma_sid_free(tdc);
	tdc->dma_desc = NULL;
	tdc->status = DMA_COMPLETE;
}