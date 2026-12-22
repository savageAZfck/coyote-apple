#include "td_to_noop_shim.h"
static void td_to_noop(struct xhci_hcd *xhci, struct xhci_virt_ep *ep,
			struct xhci_td *td, bool flip_cycle)
{
	bool unchain_links;
	struct xhci_segment *seg	= td->start_seg;
	union xhci_trb *trb		= td->start_trb;

	/* link TRBs should now be unchained, but some old HCs expect otherwise */
	unchain_links = !xhci_link_chain_quirk(xhci, ep->ring ? ep->ring->type : TYPE_STREAM);

	while (1) {
		trb_to_noop(trb, TRB_TR_NOOP, unchain_links);

		/* flip cycle if asked to */
		if (flip_cycle && trb != td->start_trb && trb != td->end_trb)
			trb->generic.field[3] ^= cpu_to_le32(TRB_CYCLE);

		if (trb == td->end_trb)
			break;

		next_trb(&seg, &trb);
	}
}