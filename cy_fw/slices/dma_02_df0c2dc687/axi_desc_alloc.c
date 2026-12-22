#include "axi_desc_alloc_shim.h"
static struct axi_dma_desc *axi_desc_alloc(u32 num)
{
	struct axi_dma_desc *desc;

	desc = kzalloc_obj(*desc, GFP_NOWAIT);
	if (!desc)
		return NULL;

	desc->hw_desc = kzalloc_objs(*desc->hw_desc, num, GFP_NOWAIT);
	if (!desc->hw_desc) {
		kfree(desc);
		return NULL;
	}
	desc->nr_hw_descs = num;

	return desc;
}