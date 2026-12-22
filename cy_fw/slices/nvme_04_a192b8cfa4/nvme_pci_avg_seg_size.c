#include "nvme_pci_avg_seg_size_shim.h"
static unsigned int nvme_pci_avg_seg_size(struct request *req)
{
	struct nvme_iod *iod = blk_mq_rq_to_pdu(req);
	unsigned int nseg;

	if (blk_rq_dma_map_coalesce(&iod->dma_state))
		nseg = 1;
	else
		nseg = blk_rq_nr_phys_segments(req);
	return DIV_ROUND_UP(blk_rq_payload_bytes(req), nseg);
}