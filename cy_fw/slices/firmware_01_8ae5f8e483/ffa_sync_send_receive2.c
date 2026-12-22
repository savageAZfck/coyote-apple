#include "ffa_sync_send_receive2_shim.h"
static int ffa_sync_send_receive2(struct ffa_device *dev,
				  struct ffa_send_direct_data2 *data)
{
	if (!drv_info->msg_direct_req2_supp)
		return -EOPNOTSUPP;

	return ffa_msg_send_direct_req2(drv_info->vm_id, dev->vm_id,
					&dev->uuid, data);
}