#include "ffa_fwk_notify_request_shim.h"
static int
ffa_fwk_notify_request(struct ffa_device *dev, ffa_fwk_notifier_cb cb,
		       void *cb_data, int notify_id)
{
	return __ffa_notify_request(dev, false, cb, cb_data, notify_id, true);
}