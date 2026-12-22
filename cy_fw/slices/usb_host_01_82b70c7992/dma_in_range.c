#include "dma_in_range_shim.h"
static bool dma_in_range(dma_addr_t dma,
			 struct xhci_segment *start_seg, union xhci_trb *start_trb,
			 struct xhci_segment *end_seg, union xhci_trb *end_trb)
{
	unsigned int pos, start, end;
	struct xhci_segment *pos_seg;
	union xhci_trb *pos_trb = xhci_dma_to_trb(start_seg, dma, &pos_seg);

	/* Is the trb dma address even part of the whole ring? */
	if (!pos_trb)
		return false;

	pos = trb_to_pos(pos_seg, pos_trb);
	start = trb_to_pos(start_seg, start_trb);
	end = trb_to_pos(end_seg, end_trb);

	/* end position is smaller than start, search range wraps around */
	if (end < start)
		return !(pos > end && pos < start);

	return (pos >= start && pos <= end);
}