#include "xhci_ist_microframes_shim.h"
static int xhci_ist_microframes(struct xhci_hcd *xhci)
{
	int ist = HCS_IST_VALUE(xhci->hcs_params2);

	if (xhci->hcs_params2 & HCS_IST_UNIT)
		ist *= 8;
	return ist;
}