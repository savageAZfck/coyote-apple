#include "nvme_pci_setup_meta_iter_shim.h"
static blk_status_t nvme_pci_setup_meta_iter(struct request *req)
{
	struct nvme_queue *nvmeq = req->mq_hctx->driver_data;
	unsigned int entries = req->nr_integrity_segments;
	struct nvme_iod *iod = blk_mq_rq_to_pdu(req);
	struct nvme_dev *dev = nvmeq->dev;
	struct nvme_sgl_desc *sg_list;
	struct blk_dma_iter iter;
	dma_addr_t sgl_dma;
	int i = 0;

	if (!blk_rq_integrity_dma_map_iter_start(req, dev->dev,
						&iod->meta_dma_state, &iter))
		return iter.status;

	switch (iter.p2pdma.map) {
	case PCI_P2PDMA_MAP_BUS_ADDR:
		iod->flags |= IOD_META_P2P;
		break;
	case PCI_P2PDMA_MAP_THRU_HOST_BRIDGE:
		iod->flags |= IOD_META_MMIO;
		break;
	case PCI_P2PDMA_MAP_NONE:
		break;
	default:
		return BLK_STS_RESOURCE;
	}

	if (blk_rq_dma_map_coalesce(&iod->meta_dma_state))
		entries = 1;

	/*
	 * The NVMe MPTR descriptor has an implicit length that the host and
	 * device must agree on to avoid data/memory corruption. We trust the
	 * kernel allocated correctly based on the format's parameters, so use
	 * the more efficient MPTR to avoid extra dma pool allocations for the
	 * SGL indirection.
	 *
	 * But for user commands, we don't necessarily know what they do, so
	 * the driver can't validate the metadata buffer size. The SGL
	 * descriptor provides an explicit length, so we're relying on that
	 * mechanism to catch any misunderstandings between the application and
	 * device.
	 *
	 * P2P DMA also needs to use the blk_dma_iter method, so mptr setup
	 * leverages this routine when that happens.
	 */
	if (!nvme_ctrl_meta_sgl_supported(&dev->ctrl) ||
	    (entries == 1 && !(nvme_req(req)->flags & NVME_REQ_USERCMD))) {
		iod->cmd.common.metadata = cpu_to_le64(iter.addr);
		iod->meta_total_len = iter.len;
		iod->meta_dma = iter.addr;
		iod->meta_descriptor = NULL;
		return BLK_STS_OK;
	}

	sg_list = dma_pool_alloc(nvmeq->descriptor_pools.small, GFP_ATOMIC,
			&sgl_dma);
	if (!sg_list)
		return BLK_STS_RESOURCE;

	iod->meta_descriptor = sg_list;
	iod->meta_dma = sgl_dma;
	iod->cmd.common.flags = NVME_CMD_SGL_METASEG;
	iod->cmd.common.metadata = cpu_to_le64(sgl_dma);
	if (entries == 1) {
		iod->meta_total_len = iter.len;
		nvme_pci_sgl_set_data(sg_list, &iter);
		return BLK_STS_OK;
	}

	sgl_dma += sizeof(*sg_list);
	do {
		nvme_pci_sgl_set_data(&sg_list[++i], &iter);
		iod->meta_total_len += iter.len;
	} while (blk_rq_integrity_dma_map_iter_next(req, dev->dev, &iter));

	nvme_pci_sgl_set_seg(sg_list, sgl_dma, i);
	if (unlikely(iter.status))
		nvme_unmap_metadata(req);
	return iter.status;
}