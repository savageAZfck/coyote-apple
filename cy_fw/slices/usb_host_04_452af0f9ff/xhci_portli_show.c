#include "xhci_portli_show_shim.h"
static int xhci_portli_show(struct seq_file *s, void *unused)
{
	struct xhci_port	*port = s->private;
	struct xhci_hcd		*xhci;
	u32			portli;

	portli = readl(&port->port_reg->portli);

	/* port without protocol capability isn't added to a roothub */
	if (!port->rhub) {
		seq_printf(s, "0x%08x\n", portli);
		return 0;
	}

	xhci = hcd_to_xhci(port->rhub->hcd);

	/* PORTLI fields are valid if port is a USB3 or eUSB2V2 port */
	if (port->rhub == &xhci->usb3_rhub)
		seq_printf(s, "0x%08x LEC=%u RLC=%u TLC=%u\n", portli,
			   PORT_LEC(portli), PORT_RX_LANES(portli), PORT_TX_LANES(portli));
	else if (xhci->hcc_params2 & HCC2_E2V2C)
		seq_printf(s, "0x%08x RDR=%u TDR=%u\n", portli,
			   PORTLI_RDR(portli), PORTLI_TDR(portli));
	else
		seq_printf(s, "0x%08x RsvdP\n", portli);

	return 0;
}