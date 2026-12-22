#include "xhci_halted_host_endpoint_shim.h"
static bool xhci_halted_host_endpoint(struct xhci_hcd *xhci, struct xhci_ep_ctx *ep_ctx,
				      unsigned int comp_code)
{
	int ep_type = CTX_TO_EP_TYPE(le32_to_cpu(ep_ctx->ep_info2));

	switch (comp_code) {
	case COMP_STALL_ERROR:
		/* on xHCI this always halts, including protocol stall */
		return true;
	case COMP_BABBLE_DETECTED_ERROR:
		/*
		 * The 0.95 spec says a babbling control endpoint is not halted.
		 * The 0.96 spec says it is. Some HW claims to be 0.95
		 * compliant, but it halts the control endpoint anyway.
		 * Check endpoint context if endpoint is halted.
		 */
		if (xhci->hci_version <= 0x95 && ep_type == CTRL_EP)
			return GET_EP_CTX_STATE(ep_ctx) == EP_STATE_HALTED;

		fallthrough;
	case COMP_USB_TRANSACTION_ERROR:
	case COMP_SPLIT_TRANSACTION_ERROR:
		/* these errors halt all non-isochronous endpoints */
		return ep_type != ISOC_IN_EP && ep_type != ISOC_OUT_EP;
	}

	return false;
}