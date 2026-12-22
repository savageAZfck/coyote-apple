#include "nvme_tryget_ns_head_shim.h"
bool nvme_tryget_ns_head(struct nvme_ns_head *head)
{
	return kref_get_unless_zero(&head->ref);
}