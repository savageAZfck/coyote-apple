#include "axi_dma_ioread64_shim.h"
static inline u64 axi_dma_ioread64(struct axi_dma_chip *chip, u32 reg)
{
	return ioread64(chip->regs + reg);
}