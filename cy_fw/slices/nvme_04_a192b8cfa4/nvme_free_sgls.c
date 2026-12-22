#include "nvme_free_sgls_shim.h"
static void nvme_free_sgls(struct request *req, struct nvme_sgl_desc *sge,
		struct nvme_sgl_desc *sg_list, unsigned int attrs)
{
	struct nvme_queue *nvmeq = req->mq_hctx->driver_data;
	enum dma_data_direction dir = rq_dma_dir(req);
	unsigned int len = le32_to_cpu(sge->length);
	struct device *dma_dev = nvmeq->dev->dev;
	unsigned int i;

	if (sge->type == (NVME_SGL_FMT_DATA_DESC << 4)) {
		dma_unmap_phys(dma_dev, le64_to_cpu(sge->addr), len, dir,
			       attrs);
		return;
	}

	for (i = 0; i < len / sizeof(*sg_list); i++)
		dma_unmap_phys(dma_dev, le64_to_cpu(sg_list[i].addr),
			le32_to_cpu(sg_list[i].length), dir, attrs);
}