#include "xhci_dma_to_trb_shim.h"
static union xhci_trb *xhci_dma_to_trb(struct xhci_segment *start_seg,
				       dma_addr_t dma,
				       struct xhci_segment **match_seg)
{
	struct xhci_segment *seg;

	xhci_for_each_ring_seg(start_seg, seg) {
		if (in_range(dma, seg->dma, TRB_SEGMENT_SIZE)) {
			if (match_seg)
				*match_seg = seg;
			return &seg->trbs[(dma - seg->dma) / sizeof(union xhci_trb)];
		}
	}

	return NULL;
}