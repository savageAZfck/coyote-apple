#include "nvme_map_metadata_shim.h"
static blk_status_t nvme_map_metadata(struct request *req)
{
	struct nvme_iod *iod = blk_mq_rq_to_pdu(req);

	if ((iod->cmd.common.flags & NVME_CMD_SGL_METABUF) &&
	    nvme_pci_metadata_use_sgls(req))
		return nvme_pci_setup_meta_iter(req);
	return nvme_pci_setup_meta_mptr(req);
}