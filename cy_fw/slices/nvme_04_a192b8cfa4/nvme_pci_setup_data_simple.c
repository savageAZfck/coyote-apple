#include "nvme_pci_setup_data_simple_shim.h"
static blk_status_t nvme_pci_setup_data_simple(struct request *req,
		enum nvme_use_sgl use_sgl)
{
	struct nvme_iod *iod = blk_mq_rq_to_pdu(req);
	struct nvme_queue *nvmeq = req->mq_hctx->driver_data;
	struct bio_vec bv = req_bvec(req);
	unsigned int prp1_offset = bv.bv_offset & (NVME_CTRL_PAGE_SIZE - 1);
	bool prp_possible = prp1_offset + bv.bv_len <= NVME_CTRL_PAGE_SIZE * 2;
	dma_addr_t dma_addr;

	if (!use_sgl && !prp_possible)
		return BLK_STS_AGAIN;
	if (is_pci_p2pdma_page(bv.bv_page))
		return BLK_STS_AGAIN;

	dma_addr = dma_map_bvec(nvmeq->dev->dev, &bv, rq_dma_dir(req), 0);
	if (dma_mapping_error(nvmeq->dev->dev, dma_addr))
		return BLK_STS_RESOURCE;
	iod->total_len = bv.bv_len;
	iod->flags |= IOD_SINGLE_SEGMENT;

	if (use_sgl == SGL_FORCED || !prp_possible) {
		iod->cmd.common.flags = NVME_CMD_SGL_METABUF;
		iod->cmd.common.dptr.sgl.addr = cpu_to_le64(dma_addr);
		iod->cmd.common.dptr.sgl.length = cpu_to_le32(bv.bv_len);
		iod->cmd.common.dptr.sgl.type = NVME_SGL_FMT_DATA_DESC << 4;
	} else {
		unsigned int first_prp_len = NVME_CTRL_PAGE_SIZE - prp1_offset;

		iod->cmd.common.dptr.prp1 = cpu_to_le64(dma_addr);
		iod->cmd.common.dptr.prp2 = 0;
		if (bv.bv_len > first_prp_len)
			iod->cmd.common.dptr.prp2 =
				cpu_to_le64(dma_addr + first_prp_len);
	}

	return BLK_STS_OK;
}