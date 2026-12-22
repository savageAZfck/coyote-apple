#include "xhci_spurious_success_tx_event_shim.h"
static bool xhci_spurious_success_tx_event(struct xhci_hcd *xhci,
					   struct xhci_ring *ring)
{
	switch (ring->old_trb_comp_code) {
	case COMP_SHORT_PACKET:
		return xhci->quirks & XHCI_SPURIOUS_SUCCESS;
	case COMP_USB_TRANSACTION_ERROR:
	case COMP_BABBLE_DETECTED_ERROR:
	case COMP_ISOCH_BUFFER_OVERRUN:
		return xhci->quirks & XHCI_ETRON_HOST &&
			ring->type == TYPE_ISOC;
	default:
		return false;
	}
}