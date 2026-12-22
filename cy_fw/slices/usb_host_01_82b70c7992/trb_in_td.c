#include "trb_in_td_shim.h"
static bool trb_in_td(struct xhci_td *td, dma_addr_t suspect_dma)
{
	return dma_in_range(suspect_dma, td->start_seg, td->start_trb,
			    td->end_seg, td->end_trb);
}