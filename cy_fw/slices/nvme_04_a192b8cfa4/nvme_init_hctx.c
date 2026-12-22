#include "nvme_init_hctx_shim.h"
static int nvme_init_hctx(struct blk_mq_hw_ctx *hctx, void *data,
			     unsigned int hctx_idx)
{
	return nvme_init_hctx_common(hctx, data, hctx_idx + 1);
}