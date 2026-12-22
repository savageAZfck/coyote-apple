#include "nvme_complete_rq_shim.h"
void nvme_complete_rq(struct request *req)
{
	trace_nvme_complete_rq(req);
	__nvme_complete_rq(req);
}