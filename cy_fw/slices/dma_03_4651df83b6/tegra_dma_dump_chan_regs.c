#include "tegra_dma_dump_chan_regs_shim.h"
static void tegra_dma_dump_chan_regs(struct tegra_dma_channel *tdc)
{
	dev_dbg(tdc2dev(tdc), "DMA Channel %d name %s register dump:\n",
		tdc->id, tdc->name);
	dev_dbg(tdc2dev(tdc), "CSR %x STA %x CSRE %x\n",
		tdc_read(tdc, tdc->regs->csr),
		tdc_read(tdc, tdc->regs->status),
		tdc_read(tdc, tdc->regs->csre));

	if (tdc->tdma->chip_data->addr_bits > 39) {
		dev_dbg(tdc2dev(tdc), "SRC %x SRC HI %x DST %x DST HI %x\n",
			tdc_read(tdc, tdc->regs->src),
			tdc_read(tdc, tdc->regs->src_high),
			tdc_read(tdc, tdc->regs->dst),
			tdc_read(tdc, tdc->regs->dst_high));
	} else {
		dev_dbg(tdc2dev(tdc), "SRC %x DST %x HI ADDR %x\n",
			tdc_read(tdc, tdc->regs->src),
			tdc_read(tdc, tdc->regs->dst),
			tdc_read(tdc, tdc->regs->high_addr));
	}

	dev_dbg(tdc2dev(tdc), "MCSEQ %x IOSEQ %x WCNT %x XFER %x WSTA %x\n",
		tdc_read(tdc, tdc->regs->mc_seq),
		tdc_read(tdc, tdc->regs->mmio_seq),
		tdc_read(tdc, tdc->regs->wcount),
		tdc_read(tdc, tdc->regs->wxfer),
		tdc_read(tdc, tdc->regs->wstatus));
	dev_dbg(tdc2dev(tdc), "DMA ERR_STA %x\n",
		tdc_read(tdc, tdc->regs->err_status));
}