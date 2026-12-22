#include "xhci_skip_sec_intr_events_shim.h"
void xhci_skip_sec_intr_events(struct xhci_hcd *xhci,
			       struct xhci_ring *ring,	struct xhci_interrupter *ir)
{
	union xhci_trb *current_trb;
	u64 erdp_reg;
	dma_addr_t deq;

	/* disable irq, ack pending interrupt and ack all pending events */
	xhci_disable_interrupter(xhci, ir);

	/* last acked event trb is in erdp reg  */
	erdp_reg = xhci_read_64(xhci, &ir->ir_set->erst_dequeue);
	deq = (dma_addr_t)(erdp_reg & ERST_PTR_MASK);
	if (!deq) {
		xhci_err(xhci, "event ring handling not required\n");
		return;
	}

	current_trb = ir->event_ring->dequeue;
	/* read cycle state of the last acked trb to find out CCS */
	ring->cycle_state = le32_to_cpu(current_trb->event_cmd.flags) & TRB_CYCLE;

	xhci_handle_events(xhci, ir, true);
}