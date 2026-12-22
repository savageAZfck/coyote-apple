#include "nvme_dma_pool_shim.h"
static inline struct dma_pool *nvme_dma_pool(struct nvme_queue *nvmeq,
		struct nvme_iod *iod)
{
	if (iod->flags & IOD_SMALL_DESCRIPTOR)
		return nvmeq->descriptor_pools.small;
	return nvmeq->descriptor_pools.large;
}