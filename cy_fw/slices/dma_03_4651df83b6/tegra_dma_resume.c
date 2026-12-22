#include "tegra_dma_resume_shim.h"
static void tegra_dma_resume(struct tegra_dma_channel *tdc)
{
	u32 val;

	val = tdc_read(tdc, tdc->regs->csre);
	val &= ~TEGRA_GPCDMA_CHAN_CSRE_PAUSE;
	tdc_write(tdc, tdc->regs->csre, val);

	tdc->status = DMA_IN_PROGRESS;
}