#include "axi_dma_iowrite64_shim.h"
static inline void
axi_dma_iowrite64(struct axi_dma_chip *chip, u32 reg, u64 val)
{
	iowrite64(val, chip->regs + reg);
}