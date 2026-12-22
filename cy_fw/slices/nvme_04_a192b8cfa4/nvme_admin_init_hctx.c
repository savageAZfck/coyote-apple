#include "nvme_admin_init_hctx_shim.h"
static int nvme_admin_init_hctx(struct blk_mq_hw_ctx *hctx, void *data,
				unsigned int hctx_idx)
{
	WARN_ON(hctx_idx != 0);
	return nvme_init_hctx_common(hctx, data, 0);
}