#include "nvme_pci_sgl_set_data_shim.h"
static void nvme_pci_sgl_set_data(struct nvme_sgl_desc *sge,
		struct blk_dma_iter *iter)
{
	sge->addr = cpu_to_le64(iter->addr);
	sge->length = cpu_to_le32(iter->len);
	sge->type = NVME_SGL_FMT_DATA_DESC << 4;
}