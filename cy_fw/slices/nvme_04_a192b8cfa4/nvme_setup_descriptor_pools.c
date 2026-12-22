#include "nvme_setup_descriptor_pools_shim.h"
static struct nvme_descriptor_pools *
nvme_setup_descriptor_pools(struct nvme_dev *dev, unsigned numa_node)
{
	struct nvme_descriptor_pools *pools = &dev->descriptor_pools[numa_node];
	size_t small_align = NVME_SMALL_POOL_SIZE;

	if (pools->small)
		return pools; /* already initialized */

	pools->large = dma_pool_create_node("nvme descriptor page", dev->dev,
			NVME_CTRL_PAGE_SIZE, NVME_CTRL_PAGE_SIZE, 0, numa_node);
	if (!pools->large)
		return ERR_PTR(-ENOMEM);

	if (dev->ctrl.quirks & NVME_QUIRK_DMAPOOL_ALIGN_512)
		small_align = 512;

	pools->small = dma_pool_create_node("nvme descriptor small", dev->dev,
			NVME_SMALL_POOL_SIZE, small_align, 0, numa_node);
	if (!pools->small) {
		dma_pool_destroy(pools->large);
		pools->large = NULL;
		return ERR_PTR(-ENOMEM);
	}

	return pools;
}