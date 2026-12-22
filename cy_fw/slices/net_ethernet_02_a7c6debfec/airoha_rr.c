#include "airoha_rr_shim.h"
u32 airoha_rr(void __iomem *base, u32 offset)
{
	return readl(base + offset);
}