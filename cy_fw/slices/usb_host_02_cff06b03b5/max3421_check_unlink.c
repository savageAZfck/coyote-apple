#include "max3421_check_unlink_shim.h"
static int
max3421_check_unlink(struct usb_hcd *hcd)
{
	struct spi_device *spi = to_spi_device(hcd->self.controller);
	struct max3421_hcd *max3421_hcd = hcd_to_max3421(hcd);
	struct max3421_ep *max3421_ep;
	struct usb_host_endpoint *ep;
	struct urb *urb, *next;
	unsigned long flags;
	int retval = 0;

	spin_lock_irqsave(&max3421_hcd->lock, flags);
	list_for_each_entry(max3421_ep, &max3421_hcd->ep_list, ep_list) {
		ep = max3421_ep->ep;
		list_for_each_entry_safe(urb, next, &ep->urb_list, urb_list) {
			if (urb->unlinked) {
				retval = 1;
				dev_dbg(&spi->dev, "%s: URB %p unlinked=%d",
					__func__, urb, urb->unlinked);
				if (urb == max3421_hcd->curr_urb) {
					max3421_hcd->urb_done = 1;
					max3421_hcd->hien &= ~(BIT(MAX3421_HI_HXFRDN_BIT) |
							       BIT(MAX3421_HI_RCVDAV_BIT));
				} else {
					usb_hcd_unlink_urb_from_ep(hcd, urb);
					spin_unlock_irqrestore(&max3421_hcd->lock,
							       flags);
					usb_hcd_giveback_urb(hcd, urb, 0);
					spin_lock_irqsave(&max3421_hcd->lock, flags);
				}
			}
		}
	}
	spin_unlock_irqrestore(&max3421_hcd->lock, flags);
	return retval;
}