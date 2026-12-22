#include "xhci_portsc_show_shim.h"
static int xhci_portsc_show(struct seq_file *s, void *unused)
{
	struct xhci_port	*port = s->private;
	u32			portsc;
	char			str[XHCI_MSG_MAX];

	portsc = xhci_portsc_readl(port);
	seq_printf(s, "%s\n", xhci_decode_portsc(str, portsc));

	return 0;
}