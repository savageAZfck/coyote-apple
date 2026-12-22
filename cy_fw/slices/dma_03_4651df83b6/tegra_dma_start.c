#include "tegra_dma_start_shim.h"
static void tegra_dma_start(struct tegra_dma_channel *tdc)
{
	struct tegra_dma_desc *dma_desc = tdc->dma_desc;
	struct tegra_dma_sg_req *sg_req;
	struct virt_dma_desc *vdesc;

	if (!dma_desc) {
		vdesc = vchan_next_desc(&tdc->vc);
		if (!vdesc)
			return;

		dma_desc = vd_to_tegra_dma_desc(vdesc);
		list_del(&vdesc->node);
		dma_desc->tdc = tdc;
		tdc->dma_desc = dma_desc;

		tegra_dma_resume(tdc);
	}

	sg_req = &dma_desc->sg_req[dma_desc->sg_idx];

	tegra_dma_program_addr(tdc, sg_req);
	tdc_write(tdc, tdc->regs->wcount, sg_req->wcount);
	tdc_write(tdc, tdc->regs->csr, 0);
	tdc_write(tdc, tdc->regs->fixed_pattern, sg_req->fixed_pattern);
	tdc_write(tdc, tdc->regs->mmio_seq, sg_req->mmio_seq);
	tdc_write(tdc, tdc->regs->mc_seq, sg_req->mc_seq);
	tdc_write(tdc, tdc->regs->csr, sg_req->csr);

	/* Start DMA */
	tdc_write(tdc, tdc->regs->csr,
		  sg_req->csr | TEGRA_GPCDMA_CSR_ENB);
}