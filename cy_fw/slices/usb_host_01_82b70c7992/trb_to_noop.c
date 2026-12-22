#include "trb_to_noop_shim.h"
static void trb_to_noop(union xhci_trb *trb, u32 noop_type, bool unchain_links)
{
	if (trb_is_link(trb)) {
		if (unchain_links)
			trb->link.control &= cpu_to_le32(~TRB_CHAIN);
	} else {
		trb->generic.field[0] = 0;
		trb->generic.field[1] = 0;
		trb->generic.field[2] = 0;
		/* Preserve only the cycle bit of this TRB */
		trb->generic.field[3] &= cpu_to_le32(TRB_CYCLE);
		trb->generic.field[3] |= cpu_to_le32(TRB_TYPE(noop_type));
	}
}