#include "ffa_sched_recv_cb_unregister_shim.h"
static int ffa_sched_recv_cb_unregister(struct ffa_device *dev)
{
	return ffa_sched_recv_cb_update(dev, NULL, NULL, false);
}