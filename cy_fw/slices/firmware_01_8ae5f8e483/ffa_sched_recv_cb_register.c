#include "ffa_sched_recv_cb_register_shim.h"
static int ffa_sched_recv_cb_register(struct ffa_device *dev,
				      ffa_sched_recv_cb cb, void *cb_data)
{
	return ffa_sched_recv_cb_update(dev, cb, cb_data, true);
}