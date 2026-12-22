#include "nvme_del_queue_end_shim.h"
static enum rq_end_io_ret nvme_del_queue_end(struct request *req,
					     blk_status_t error,
					     const struct io_comp_batch *iob)
{
	struct nvme_queue *nvmeq = req->end_io_data;

	blk_mq_free_request(req);
	complete(&nvmeq->delete_done);
	return RQ_END_IO_NONE;
}