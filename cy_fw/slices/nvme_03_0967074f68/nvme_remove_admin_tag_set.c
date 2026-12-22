#include "nvme_remove_admin_tag_set_shim.h"
void nvme_remove_admin_tag_set(struct nvme_ctrl *ctrl)
{
	/*
	 * As we're about to destroy the queue and free tagset
	 * we can not have keep-alive work running.
	 */
	nvme_stop_keep_alive(ctrl);
	blk_mq_destroy_queue(ctrl->admin_q);
	if (ctrl->fabrics_q)
		blk_mq_destroy_queue(ctrl->fabrics_q);
	blk_mq_free_tag_set(ctrl->admin_tagset);
}