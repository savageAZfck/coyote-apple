#include "nvme_unmap_data_shim.h"
static void nvme_unmap_data(struct request *req)
{
	enum pci_p2pdma_map_type map = PCI_P2PDMA_MAP_NONE;
	struct nvme_iod *iod = blk_mq_rq_to_pdu(req);
	struct nvme_queue *nvmeq = req->mq_hctx->driver_data;
	struct device *dma_dev = nvmeq->dev->dev;
	unsigned int attrs = 0;

	if (iod->flags & IOD_SINGLE_SEGMENT) {
		static_assert(offsetof(union nvme_data_ptr, prp1) ==
				offsetof(union nvme_data_ptr, sgl.addr));
		dma_unmap_page(dma_dev, le64_to_cpu(iod->cmd.common.dptr.prp1),
				iod->total_len, rq_dma_dir(req));
		return;
	}

	if (iod->flags & IOD_DATA_P2P)
		map = PCI_P2PDMA_MAP_BUS_ADDR;
	else if (iod->flags & IOD_DATA_MMIO) {
		map = PCI_P2PDMA_MAP_THRU_HOST_BRIDGE;
		attrs |= DMA_ATTR_MMIO;
	}

	if (!blk_rq_dma_unmap(req, dma_dev, &iod->dma_state, iod->total_len,
			      map)) {
		if (nvme_pci_cmd_use_sgl(&iod->cmd))
			nvme_free_sgls(req, &iod->cmd.common.dptr.sgl,
			               iod->descriptors[0], attrs);
		else
			nvme_free_prps(req, attrs);
	}

	if (iod->nr_descriptors)
		nvme_free_descriptors(req);
}