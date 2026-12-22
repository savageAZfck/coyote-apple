#include "nvme_pci_setup_meta_mptr_shim.h"
static blk_status_t nvme_pci_setup_meta_mptr(struct request *req)
{
	struct nvme_iod *iod = blk_mq_rq_to_pdu(req);
	struct nvme_queue *nvmeq = req->mq_hctx->driver_data;
	struct bio_vec bv = rq_integrity_vec(req);

	if (is_pci_p2pdma_page(bv.bv_page))
		return nvme_pci_setup_meta_iter(req);

	iod->meta_dma = dma_map_bvec(nvmeq->dev->dev, &bv, rq_dma_dir(req), 0);
	if (dma_mapping_error(nvmeq->dev->dev, iod->meta_dma))
		return BLK_STS_IOERR;
	iod->cmd.common.metadata = cpu_to_le64(iod->meta_dma);
	iod->flags |= IOD_SINGLE_META_SEGMENT;
	return BLK_STS_OK;
}