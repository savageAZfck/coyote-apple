#include "nvme_pci_setup_data_sgl_shim.h"
static blk_status_t nvme_pci_setup_data_sgl(struct request *req,
		struct blk_dma_iter *iter)
{
	struct nvme_iod *iod = blk_mq_rq_to_pdu(req);
	struct nvme_queue *nvmeq = req->mq_hctx->driver_data;
	unsigned int entries = blk_rq_nr_phys_segments(req);
	struct nvme_sgl_desc *sg_list;
	dma_addr_t sgl_dma;
	unsigned int mapped = 0;

	/* set the transfer type as SGL */
	iod->cmd.common.flags = NVME_CMD_SGL_METABUF;

	if (entries == 1 || blk_rq_dma_map_coalesce(&iod->dma_state)) {
		nvme_pci_sgl_set_data(&iod->cmd.common.dptr.sgl, iter);
		iod->total_len += iter->len;
		return BLK_STS_OK;
	}

	if (entries <= NVME_SMALL_POOL_SIZE / sizeof(*sg_list))
		iod->flags |= IOD_SMALL_DESCRIPTOR;

	sg_list = dma_pool_alloc(nvme_dma_pool(nvmeq, iod), GFP_ATOMIC,
			&sgl_dma);
	if (!sg_list)
		return BLK_STS_RESOURCE;
	iod->descriptors[iod->nr_descriptors++] = sg_list;

	do {
		if (WARN_ON_ONCE(mapped == entries)) {
			iter->status = BLK_STS_IOERR;
			break;
		}
		nvme_pci_sgl_set_data(&sg_list[mapped++], iter);
		iod->total_len += iter->len;
	} while (blk_rq_dma_map_iter_next(req, nvmeq->dev->dev, iter));

	nvme_pci_sgl_set_seg(&iod->cmd.common.dptr.sgl, sgl_dma, mapped);
	if (unlikely(iter->status))
		nvme_unmap_data(req);
	return iter->status;
}