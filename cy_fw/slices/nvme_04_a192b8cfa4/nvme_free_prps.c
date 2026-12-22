#include "nvme_free_prps_shim.h"
static void nvme_free_prps(struct request *req, unsigned int attrs)
{
	struct nvme_iod *iod = blk_mq_rq_to_pdu(req);
	struct nvme_queue *nvmeq = req->mq_hctx->driver_data;
	unsigned int i;

	for (i = 0; i < iod->nr_dma_vecs; i++)
		dma_unmap_phys(nvmeq->dev->dev, iod->dma_vecs[i].addr,
			       iod->dma_vecs[i].len, rq_dma_dir(req), attrs);
	mempool_free(iod->dma_vecs, nvmeq->dev->dmavec_mempool);
}