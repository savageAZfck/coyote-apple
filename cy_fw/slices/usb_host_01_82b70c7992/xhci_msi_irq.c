#include "xhci_msi_irq_shim.h"
irqreturn_t xhci_msi_irq(int irq, void *hcd)
{
	return xhci_irq(hcd);
}