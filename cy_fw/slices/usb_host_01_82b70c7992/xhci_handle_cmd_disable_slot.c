#include "xhci_handle_cmd_disable_slot_shim.h"
static void xhci_handle_cmd_disable_slot(struct xhci_hcd *xhci, int slot_id,
					u32 cmd_comp_code)
{
	struct xhci_virt_device *virt_dev;
	struct xhci_slot_ctx *slot_ctx;

	virt_dev = xhci->devs[slot_id];
	if (!virt_dev)
		return;

	slot_ctx = xhci_get_slot_ctx(xhci, virt_dev->out_ctx);
	trace_xhci_handle_cmd_disable_slot(slot_ctx);

	if (xhci->quirks & XHCI_EP_LIMIT_QUIRK)
		/* Delete default control endpoint resources */
		xhci_free_device_endpoint_resources(xhci, virt_dev, true);
	if (cmd_comp_code == COMP_SUCCESS) {
		xhci->dcbaa->dev_context_ptrs[slot_id] = 0;
		xhci->devs[slot_id] = NULL;
	}
}