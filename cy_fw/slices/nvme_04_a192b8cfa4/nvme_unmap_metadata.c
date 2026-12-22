#include "nvme_unmap_metadata_shim.h"
static void nvme_unmap_metadata(struct request *req)
{
	struct nvme_queue *nvmeq = req->mq_hctx->driver_data;
	enum pci_p2pdma_map_type map = PCI_P2PDMA_MAP_NONE;
	enum dma_data_direction dir = rq_dma_dir(req);
	struct nvme_iod *iod = blk_mq_rq_to_pdu(req);
	struct device *dma_dev = nvmeq->dev->dev;
	struct nvme_sgl_desc *sge = iod->meta_descriptor;
	unsigned int attrs = 0;

	if (iod->flags & IOD_SINGLE_META_SEGMENT) {
		dma_unmap_page(dma_dev, iod->meta_dma,
			       rq_integrity_vec(req).bv_len,
			       rq_dma_dir(req));
		return;
	}

	if (iod->flags & IOD_META_P2P)
		map = PCI_P2PDMA_MAP_BUS_ADDR;
	else if (iod->flags & IOD_META_MMIO) {
		map = PCI_P2PDMA_MAP_THRU_HOST_BRIDGE;
		attrs |= DMA_ATTR_MMIO;
	}

	if (!blk_rq_dma_unmap(req, dma_dev, &iod->meta_dma_state,
			      iod->meta_total_len, map)) {
		if (nvme_pci_cmd_use_meta_sgl(&iod->cmd))
			nvme_free_sgls(req, sge, &sge[1], attrs);
		else
			dma_unmap_phys(dma_dev, iod->meta_dma,
				       iod->meta_total_len, dir, attrs);
	}

	if (iod->meta_descriptor)
		dma_pool_free(nvmeq->descriptor_pools.small,
			      iod->meta_descriptor, iod->meta_dma);
}