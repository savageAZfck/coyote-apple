#include "vub300_usb_bulk_msg_completion_shim.h"
static void vub300_usb_bulk_msg_completion(struct urb *urb)
{				/* urb completion handler - hardirq */
	complete((struct completion *)urb->context);
}