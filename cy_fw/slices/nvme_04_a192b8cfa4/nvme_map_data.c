#include "nvme_map_data_shim.h"
static blk_status_t nvme_map_data(struct request *req)
{
	struct nvme_iod *iod = blk_mq_rq_to_pdu(req);
	struct nvme_queue *nvmeq = req->mq_hctx->driver_data;
	struct nvme_dev *dev = nvmeq->dev;
	enum nvme_use_sgl use_sgl = nvme_pci_use_sgls(dev, req);
	struct blk_dma_iter iter;
	blk_status_t ret;

	/*
	 * Try to skip the DMA iterator for single segment requests, as that
	 * significantly improves performances for small I/O sizes.
	 */
	if (blk_rq_nr_phys_segments(req) == 1) {
		ret = nvme_pci_setup_data_simple(req, use_sgl);
		if (ret != BLK_STS_AGAIN)
			return ret;
	}

	if (!blk_rq_dma_map_iter_start(req, dev->dev, &iod->dma_state, &iter))
		return iter.status;

	switch (iter.p2pdma.map) {
	case PCI_P2PDMA_MAP_BUS_ADDR:
		iod->flags |= IOD_DATA_P2P;
		break;
	case PCI_P2PDMA_MAP_THRU_HOST_BRIDGE:
		iod->flags |= IOD_DATA_MMIO;
		break;
	case PCI_P2PDMA_MAP_NONE:
		break;
	default:
		return BLK_STS_RESOURCE;
	}

	if (use_sgl == SGL_FORCED ||
	    (use_sgl == SGL_SUPPORTED &&
	     (sgl_threshold && nvme_pci_avg_seg_size(req) >= sgl_threshold)))
		return nvme_pci_setup_data_sgl(req, &iter);
	return nvme_pci_setup_data_prp(req, &iter);
}