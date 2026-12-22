#include "nvme_max_io_queues_shim.h"
static unsigned int nvme_max_io_queues(struct nvme_dev *dev)
{
	/*
	 * If tags are shared with admin queue (Apple bug), then
	 * make sure we only use one IO queue.
	 */
	if (dev->ctrl.quirks & NVME_QUIRK_SHARED_TAGS)
		return 1;
	return blk_mq_num_possible_queues(0) + dev->nr_write_queues +
		dev->nr_poll_queues;
}