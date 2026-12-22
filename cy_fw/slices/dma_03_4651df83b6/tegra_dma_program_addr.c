#include "tegra_dma_program_addr_shim.h"
static void tegra_dma_program_addr(struct tegra_dma_channel *tdc,
				   struct tegra_dma_sg_req *sg_req)
{
	tdc_write(tdc, tdc->regs->src, lower_32_bits(sg_req->src));
	tdc_write(tdc, tdc->regs->dst, lower_32_bits(sg_req->dst));

	if (tdc->tdma->chip_data->addr_bits > 39) {
		tdc_write(tdc, tdc->regs->src_high, upper_32_bits(sg_req->src));
		tdc_write(tdc, tdc->regs->dst_high, upper_32_bits(sg_req->dst));
	} else {
		u32 src_high = FIELD_PREP(TEGRA_GPCDMA_HIGH_ADDR_SRC_PTR,
					      upper_32_bits(sg_req->src));
		u32 dst_high = FIELD_PREP(TEGRA_GPCDMA_HIGH_ADDR_DST_PTR,
					      upper_32_bits(sg_req->dst));

		tdc_write(tdc, tdc->regs->high_addr, src_high | dst_high);
	}
}