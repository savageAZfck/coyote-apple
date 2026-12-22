#include "inc_enq_past_link_shim.h"
static void inc_enq_past_link(struct xhci_hcd *xhci, struct xhci_ring *ring, u32 chain)
{
	unsigned int link_trb_count = 0;

	while (trb_is_link(ring->enqueue)) {

		/*
		 * Section 6.4.4.1 of the 0.95 spec says link TRBs cannot have the chain bit
		 * set, but other sections talk about dealing with the chain bit set. This was
		 * fixed in the 0.96 specification errata, but we have to assume that all 0.95
		 * xHCI hardware can't handle the chain bit being cleared on a link TRB.
		 *
		 * On 0.95 and some 0.96 HCs the chain bit is set once at segment initalization
		 * and never changed here. On all others, modify it as requested by the caller.
		 */
		if (!xhci_link_chain_quirk(xhci, ring->type)) {
			ring->enqueue->link.control &= cpu_to_le32(~TRB_CHAIN);
			ring->enqueue->link.control |= cpu_to_le32(chain);
		}

		/* Give this link TRB to the hardware */
		wmb();
		ring->enqueue->link.control ^= cpu_to_le32(TRB_CYCLE);

		/* Toggle the cycle bit after the last ring segment. */
		if (link_trb_toggles_cycle(ring->enqueue))
			ring->cycle_state ^= 1;

		ring->enq_seg = ring->enq_seg->next;
		ring->enqueue = ring->enq_seg->trbs;

		trace_xhci_inc_enq(ring);

		if (link_trb_count++ > ring->num_segs) {
			xhci_warn(xhci, "Link TRB loop at enqueue\n");
			break;
		}
	}
}