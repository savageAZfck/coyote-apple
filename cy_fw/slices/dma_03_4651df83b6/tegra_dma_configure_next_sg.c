#include "tegra_dma_configure_next_sg_shim.h"
static void tegra_dma_configure_next_sg(struct tegra_dma_channel *tdc)
{
	struct tegra_dma_desc *dma_desc = tdc->dma_desc;
	struct tegra_dma_sg_req *sg_req;
	int ret;
	u32 val;

	dma_desc->sg_idx++;

	/* Reset the sg index for cyclic transfers */
	if (dma_desc->sg_idx == dma_desc->sg_count)
		dma_desc->sg_idx = 0;

	/* Configure next transfer immediately after DMA is busy */
	ret = readl_relaxed_poll_timeout_atomic(tdc->tdma->base_addr +
			tdc->chan_base_offset + tdc->regs->status,
			val,
			(val & TEGRA_GPCDMA_STATUS_BUSY), 0,
			TEGRA_GPCDMA_BURST_COMPLETION_TIMEOUT);
	if (ret)
		return;

	sg_req = &dma_desc->sg_req[dma_desc->sg_idx];

	tdc_write(tdc, tdc->regs->wcount, sg_req->wcount);
	tegra_dma_program_addr(tdc, sg_req);

	/* Start DMA */
	tdc_write(tdc, tdc->regs->csr,
		  sg_req->csr | TEGRA_GPCDMA_CSR_ENB);
}