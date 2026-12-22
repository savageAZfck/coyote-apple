#include "nvme_admin_ctrl_shim.h"
static inline bool nvme_admin_ctrl(struct nvme_ctrl *ctrl)
{
	return ctrl->cntrltype == NVME_CTRL_ADMIN;
}