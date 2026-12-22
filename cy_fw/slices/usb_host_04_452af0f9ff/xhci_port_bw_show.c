#include "xhci_port_bw_show_shim.h"
static int xhci_port_bw_show(struct xhci_hcd *xhci, u8 dev_speed,
				struct seq_file *s)
{
	unsigned int			i;
	int				ret;
	struct xhci_container_ctx	*ctx;
	struct usb_hcd			*hcd = xhci_to_hcd(xhci);
	struct device			*dev = hcd->self.controller;

	ret = pm_runtime_get_sync(dev);
	if (ret < 0)
		return ret;

	ctx = xhci_alloc_port_bw_ctx(xhci, 0);
	if (!ctx) {
		pm_runtime_put_sync(dev);
		return -ENOMEM;
	}

	/* get roothub port bandwidth */
	ret = xhci_get_port_bandwidth(xhci, ctx, dev_speed);
	if (ret)
		goto err_out;

	/* print all roothub ports available bandwidth
	 * refer to xhci rev1_2 protocol 6.2.6 , byte 0 is reserved
	 */
	for (i = 1; i <= xhci->max_ports; i++)
		seq_printf(s, "port[%d] available bw: %d%%.\n", i,
				ctx->bytes[i]);
err_out:
	pm_runtime_put_sync(dev);
	xhci_free_port_bw_ctx(xhci, ctx);
	return ret;
}