#include "ffa_sched_recv_cb_update_shim.h"
static int
ffa_sched_recv_cb_update(struct ffa_device *dev, ffa_sched_recv_cb callback,
			 void *cb_data, bool is_registration)
{
	struct ffa_dev_part_info *partition = NULL;
	struct list_head *phead;
	bool cb_valid;

	if (ffa_notifications_disabled())
		return -EOPNOTSUPP;

	phead = xa_load(&drv_info->partition_info, dev->vm_id);
	if (!phead) {
		pr_err("%s: Invalid partition ID 0x%x\n", __func__, dev->vm_id);
		return -EINVAL;
	}

	list_for_each_entry(partition, phead, node)
		if (partition->dev == dev)
			break;

	if (&partition->node == phead) {
		pr_err("%s: No such partition ID 0x%x\n", __func__, dev->vm_id);
		return -EINVAL;
	}

	write_lock(&partition->rw_lock);

	cb_valid = !!partition->callback;
	if (!(is_registration ^ cb_valid)) {
		write_unlock(&partition->rw_lock);
		return -EINVAL;
	}

	partition->callback = callback;
	partition->cb_data = cb_data;

	write_unlock(&partition->rw_lock);
	return 0;
}