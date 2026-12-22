#include "xhci_ss_bw_show_shim.h"
static int xhci_ss_bw_show(struct seq_file *s, void *unused)
{
	int ret;
	struct xhci_hcd		*xhci = (struct xhci_hcd *)s->private;

	ret = xhci_port_bw_show(xhci, USB_SPEED_SUPER, s);
	return ret;
}