#include "nvme_prep_rq_shim.h"
static blk_status_t nvme_prep_rq(struct request *req)
{
	struct nvme_iod *iod = blk_mq_rq_to_pdu(req);
	blk_status_t ret;

	iod->flags = 0;
	iod->nr_descriptors = 0;
	iod->total_len = 0;
	iod->meta_total_len = 0;
	iod->nr_dma_vecs = 0;

	ret = nvme_setup_cmd(req->q->queuedata, req);
	if (ret)
		return ret;

	if (blk_rq_nr_phys_segments(req)) {
		ret = nvme_map_data(req);
		if (ret)
			goto out_free_cmd;
	}

	if (blk_integrity_rq(req)) {
		ret = nvme_map_metadata(req);
		if (ret)
			goto out_unmap_data;
	}

	nvme_start_request(req);
	return BLK_STS_OK;
out_unmap_data:
	if (blk_rq_nr_phys_segments(req))
		nvme_unmap_data(req);
out_free_cmd:
	nvme_cleanup_cmd(req);
	return ret;
}