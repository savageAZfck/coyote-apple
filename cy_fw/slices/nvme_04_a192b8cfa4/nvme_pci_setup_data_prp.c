#include "nvme_pci_setup_data_prp_shim.h"
static blk_status_t nvme_pci_setup_data_prp(struct request *req,
		struct blk_dma_iter *iter)
{
	struct nvme_iod *iod = blk_mq_rq_to_pdu(req);
	struct nvme_queue *nvmeq = req->mq_hctx->driver_data;
	unsigned int length = blk_rq_payload_bytes(req);
	dma_addr_t prp1_dma, prp2_dma = 0;
	unsigned int prp_len, i;
	__le64 *prp_list;

	if (!nvme_pci_prp_save_mapping(req, nvmeq->dev->dev, iter))
		return iter->status;

	/*
	 * PRP1 always points to the start of the DMA transfers.
	 *
	 * This is the only PRP (except for the list entries) that could be
	 * non-aligned.
	 */
	prp1_dma = iter->addr;
	prp_len = min(length, NVME_CTRL_PAGE_SIZE -
			(iter->addr & (NVME_CTRL_PAGE_SIZE - 1)));
	iod->total_len += prp_len;
	iter->addr += prp_len;
	iter->len -= prp_len;
	length -= prp_len;
	if (!length)
		goto done;

	if (!nvme_pci_prp_iter_next(req, nvmeq->dev->dev, iter)) {
		if (WARN_ON_ONCE(!iter->status))
			goto bad_sgl;
		goto done;
	}

	/*
	 * PRP2 is usually a list, but can point to data if all data to be
	 * transferred fits into PRP1 + PRP2:
	 */
	if (length <= NVME_CTRL_PAGE_SIZE) {
		prp2_dma = iter->addr;
		iod->total_len += length;
		goto done;
	}

	if (DIV_ROUND_UP(length, NVME_CTRL_PAGE_SIZE) <=
	    NVME_SMALL_POOL_SIZE / sizeof(__le64))
		iod->flags |= IOD_SMALL_DESCRIPTOR;

	prp_list = dma_pool_alloc(nvme_dma_pool(nvmeq, iod), GFP_ATOMIC,
			&prp2_dma);
	if (!prp_list) {
		iter->status = BLK_STS_RESOURCE;
		goto done;
	}
	iod->descriptors[iod->nr_descriptors++] = prp_list;

	i = 0;
	for (;;) {
		prp_list[i++] = cpu_to_le64(iter->addr);
		prp_len = min(length, NVME_CTRL_PAGE_SIZE);
		if (WARN_ON_ONCE(iter->len < prp_len))
			goto bad_sgl;

		iod->total_len += prp_len;
		iter->addr += prp_len;
		iter->len -= prp_len;
		length -= prp_len;
		if (!length)
			break;

		if (!nvme_pci_prp_iter_next(req, nvmeq->dev->dev, iter)) {
			if (WARN_ON_ONCE(!iter->status))
				goto bad_sgl;
			goto done;
		}

		/*
		 * If we've filled the entire descriptor, allocate a new that is
		 * pointed to be the last entry in the previous PRP list.  To
		 * accommodate for that move the last actual entry to the new
		 * descriptor.
		 */
		if (i == NVME_CTRL_PAGE_SIZE >> 3) {
			__le64 *old_prp_list = prp_list;
			dma_addr_t prp_list_dma;

			prp_list = dma_pool_alloc(nvmeq->descriptor_pools.large,
					GFP_ATOMIC, &prp_list_dma);
			if (!prp_list) {
				iter->status = BLK_STS_RESOURCE;
				goto done;
			}
			iod->descriptors[iod->nr_descriptors++] = prp_list;

			prp_list[0] = old_prp_list[i - 1];
			old_prp_list[i - 1] = cpu_to_le64(prp_list_dma);
			i = 1;
		}
	}

done:
	/*
	 * nvme_unmap_data uses the DPT field in the SQE to tear down the
	 * mapping, so initialize it even for failures.
	 */
	iod->cmd.common.dptr.prp1 = cpu_to_le64(prp1_dma);
	iod->cmd.common.dptr.prp2 = cpu_to_le64(prp2_dma);
	if (unlikely(iter->status))
		nvme_unmap_data(req);
	return iter->status;

bad_sgl:
	dev_err_once(nvmeq->dev->dev,
		"Incorrectly formed request for payload:%d nents:%d\n",
		blk_rq_payload_bytes(req), blk_rq_nr_phys_segments(req));
	return BLK_STS_IOERR;
}