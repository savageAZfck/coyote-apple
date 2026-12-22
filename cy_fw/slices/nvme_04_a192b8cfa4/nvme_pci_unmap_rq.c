#include "nvme_pci_unmap_rq_shim.h"
static __always_inline void nvme_pci_unmap_rq(struct request *req)
{
	if (blk_integrity_rq(req))
		nvme_unmap_metadata(req);
	if (blk_rq_nr_phys_segments(req))
		nvme_unmap_data(req);
}