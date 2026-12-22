#include "ffa_notify_request_shim.h"
static int ffa_notify_request(struct ffa_device *dev, bool is_per_vcpu,
			      ffa_notifier_cb cb, void *cb_data, int notify_id)
{
	return __ffa_notify_request(dev, is_per_vcpu, cb, cb_data, notify_id,
				    false);
}