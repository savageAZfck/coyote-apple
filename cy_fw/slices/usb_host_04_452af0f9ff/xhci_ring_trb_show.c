#include "xhci_ring_trb_show_shim.h"
static int xhci_ring_trb_show(struct seq_file *s, void *unused)
{
	struct xhci_ring	*ring = *(struct xhci_ring **)s->private;
	struct xhci_segment	*seg = ring->first_seg;

	xhci_for_each_ring_seg(ring->first_seg, seg)
		xhci_ring_dump_segment(s, seg);

	return 0;
}