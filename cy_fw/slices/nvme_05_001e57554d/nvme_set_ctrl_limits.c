#include "nvme_set_ctrl_limits_shim.h"
static void nvme_set_ctrl_limits(struct nvme_ctrl *ctrl,
		struct queue_limits *lim, bool is_admin)
{
	lim->max_hw_sectors = ctrl->max_hw_sectors;
	lim->max_segments = min_t(u32, USHRT_MAX,
		min_not_zero(nvme_max_drv_segments(ctrl), ctrl->max_segments));
	lim->max_integrity_segments = ctrl->max_integrity_segments;
	lim->virt_boundary_mask = ctrl->ops->get_virt_boundary(ctrl, is_admin);
	lim->max_segment_size = UINT_MAX;
	lim->dma_alignment = 3;
}