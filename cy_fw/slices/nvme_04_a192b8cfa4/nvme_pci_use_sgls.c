#include "nvme_pci_use_sgls_shim.h"
static inline enum nvme_use_sgl nvme_pci_use_sgls(struct nvme_dev *dev,
		struct request *req)
{
	struct nvme_queue *nvmeq = req->mq_hctx->driver_data;

	if (nvmeq->qid && nvme_ctrl_sgl_supported(&dev->ctrl)) {
		/*
		 * When the controller is capable of using SGL, there are
		 * several conditions that we force to use it:
		 *
		 * 1. A request containing page gaps within the controller's
		 *    mask can not use the PRP format.
		 *
		 * 2. User commands use SGL because that lets the device
		 *    validate the requested transfer lengths.
		 *
		 * 3. Multiple integrity segments must use SGL as that's the
		 *    only way to describe such a command in NVMe.
		 */
		if (req_phys_gap_mask(req) & (NVME_CTRL_PAGE_SIZE - 1) ||
		    nvme_req(req)->flags & NVME_REQ_USERCMD ||
		    req->nr_integrity_segments > 1)
			return SGL_FORCED;
		return SGL_SUPPORTED;
	}

	return SGL_UNSUPPORTED;
}