#include "apple_nvme_free_ctrl_shim.h"
static void apple_nvme_free_ctrl(struct nvme_ctrl *ctrl)
{
	put_device(ctrl->dev);
}