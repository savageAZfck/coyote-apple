#include "airoha_wr_shim.h"
void airoha_wr(void __iomem *base, u32 offset, u32 val)
{
	writel(val, base + offset);
}