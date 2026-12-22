#include "nvme_init_hctx_common_shim.h"
static int nvme_init_hctx_common(struct blk_mq_hw_ctx *hctx, void *data,
		unsigned qid)
{
	struct nvme_dev *dev = to_nvme_dev(data);
	struct nvme_queue *nvmeq = &dev->queues[qid];
	struct nvme_descriptor_pools *pools;
	struct blk_mq_tags *tags;

	tags = qid ? dev->tagset.tags[qid - 1] : dev->admin_tagset.tags[0];
	WARN_ON(tags != hctx->tags);
	pools = nvme_setup_descriptor_pools(dev, hctx->numa_node);
	if (IS_ERR(pools))
		return PTR_ERR(pools);

	nvmeq->descriptor_pools = *pools;
	hctx->driver_data = nvmeq;
	return 0;
}