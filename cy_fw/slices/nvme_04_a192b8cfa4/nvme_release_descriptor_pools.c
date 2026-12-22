#include "nvme_release_descriptor_pools_shim.h"
static void nvme_release_descriptor_pools(struct nvme_dev *dev)
{
	unsigned i;

	for (i = 0; i < nr_node_ids; i++) {
		struct nvme_descriptor_pools *pools = &dev->descriptor_pools[i];

		dma_pool_destroy(pools->large);
		dma_pool_destroy(pools->small);
	}
}