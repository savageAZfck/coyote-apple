#include "nvme_pci_prp_save_mapping_shim.h"
static bool nvme_pci_prp_save_mapping(struct request *req,
				      struct device *dma_dev,
				      struct blk_dma_iter *iter)
{
	struct nvme_iod *iod = blk_mq_rq_to_pdu(req);

	if (dma_use_iova(&iod->dma_state) || !dma_need_unmap(dma_dev))
		return true;

	if (!iod->nr_dma_vecs) {
		struct nvme_queue *nvmeq = req->mq_hctx->driver_data;

		iod->dma_vecs = mempool_alloc(nvmeq->dev->dmavec_mempool,
				GFP_ATOMIC);
		if (!iod->dma_vecs) {
			iter->status = BLK_STS_RESOURCE;
			return false;
		}
	}

	iod->dma_vecs[iod->nr_dma_vecs].addr = iter->addr;
	iod->dma_vecs[iod->nr_dma_vecs].len = iter->len;
	iod->nr_dma_vecs++;
	return true;
}