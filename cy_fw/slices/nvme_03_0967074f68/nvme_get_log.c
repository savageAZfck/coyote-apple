#include "nvme_get_log_shim.h"
int nvme_get_log(struct nvme_ctrl *ctrl, u32 nsid, u8 log_page, u8 lsp, u8 csi,
		void *log, size_t size, u64 offset)
{
	return nvme_get_log_lsi(ctrl, nsid, log_page, lsp, csi, log, size,
			offset, 0);
}