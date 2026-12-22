#include "trb_to_pos_shim.h"
static unsigned int trb_to_pos(struct xhci_segment *seg, union xhci_trb *trb)
{
	return seg->num * TRBS_PER_SEGMENT + (trb - seg->trbs);
}