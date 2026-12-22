#include "ffa_indirect_msg_send_shim.h"
static int ffa_indirect_msg_send(struct ffa_device *dev, void *buf, size_t sz)
{
	return ffa_msg_send2(dev, drv_info->vm_id, buf, sz);
}