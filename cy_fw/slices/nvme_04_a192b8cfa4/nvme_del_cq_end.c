#include "nvme_del_cq_end_shim.h"
static enum rq_end_io_ret nvme_del_cq_end(struct request *req,
					  blk_status_t error,
					  const struct io_comp_batch *iob)
{
	struct nvme_queue *nvmeq = req->end_io_data;

	if (error)
		set_bit(NVMEQ_DELETE_ERROR, &nvmeq->flags);

	return nvme_del_queue_end(req, error, iob);
}