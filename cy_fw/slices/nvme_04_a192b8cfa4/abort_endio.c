#include "abort_endio_shim.h"
static enum rq_end_io_ret abort_endio(struct request *req, blk_status_t error,
				      const struct io_comp_batch *iob)
{
	struct nvme_queue *nvmeq = req->mq_hctx->driver_data;

	dev_warn(nvmeq->dev->ctrl.device,
		 "Abort status: 0x%x", nvme_req(req)->status);
	atomic_inc(&nvmeq->dev->ctrl.abort_limit);
	blk_mq_free_request(req);
	return RQ_END_IO_NONE;
}