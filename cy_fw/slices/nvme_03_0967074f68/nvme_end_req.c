#include "nvme_end_req_shim.h"
void nvme_end_req(struct request *req)
{
	blk_status_t status = nvme_error_status(nvme_req(req)->status);

	__nvme_end_req(req);
	blk_mq_end_request(req, status);
}