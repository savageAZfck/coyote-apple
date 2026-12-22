#include "xhci_clear_interrupt_pending_shim.h"
static void xhci_clear_interrupt_pending(struct xhci_interrupter *ir)
{
	if (!ir->ip_autoclear) {
		u32 iman;

		iman = readl(&ir->ir_set->iman);
		iman |= IMAN_IP;
		writel(iman, &ir->ir_set->iman);

		/* Read operation to guarantee the write has been flushed from posted buffers */
		readl(&ir->ir_set->iman);
	}
}