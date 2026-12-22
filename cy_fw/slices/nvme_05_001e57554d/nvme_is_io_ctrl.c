#include "nvme_is_io_ctrl_shim.h"
static inline bool nvme_is_io_ctrl(struct nvme_ctrl *ctrl)
{
	return !nvme_discovery_ctrl(ctrl) && !nvme_admin_ctrl(ctrl);
}