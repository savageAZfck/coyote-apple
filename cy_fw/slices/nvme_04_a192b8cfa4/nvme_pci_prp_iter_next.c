#include "nvme_pci_prp_iter_next_shim.h"
static bool nvme_pci_prp_iter_next(struct request *req, struct device *dma_dev,
		struct blk_dma_iter *iter)
{
	if (iter->len)
		return true;
	if (!blk_rq_dma_map_iter_next(req, dma_dev, iter))
		return false;
	return nvme_pci_prp_save_mapping(req, dma_dev, iter);
}