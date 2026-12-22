#include "ffa_fwk_notify_relinquish_shim.h"
static int ffa_fwk_notify_relinquish(struct ffa_device *dev, int notify_id)
{
	return __ffa_notify_relinquish(dev, notify_id, true);
}