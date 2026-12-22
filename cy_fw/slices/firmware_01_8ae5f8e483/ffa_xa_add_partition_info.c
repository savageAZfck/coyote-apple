#include "ffa_xa_add_partition_info_shim.h"
static int ffa_xa_add_partition_info(struct ffa_device *dev)
{
	struct ffa_dev_part_info *info;
	struct list_head *head, *phead;
	int ret = -ENOMEM;

	phead = xa_load(&drv_info->partition_info, dev->vm_id);
	if (phead) {
		head = phead;
		list_for_each_entry(info, head, node) {
			if (info->dev == dev) {
				pr_err("%s: duplicate dev %p part ID 0x%x\n",
				       __func__, dev, dev->vm_id);
				return -EEXIST;
			}
		}
	}

	info = kzalloc_obj(*info);
	if (!info)
		return ret;

	rwlock_init(&info->rw_lock);
	info->dev = dev;

	if (!phead) {
		phead = kzalloc_obj(*phead);
		if (!phead)
			goto free_out;

		INIT_LIST_HEAD(phead);

		ret = xa_insert(&drv_info->partition_info, dev->vm_id, phead,
				GFP_KERNEL);
		if (ret) {
			pr_err("%s: failed to save part ID 0x%x Ret:%d\n",
			       __func__, dev->vm_id, ret);
			goto free_out;
		}
	}
	list_add(&info->node, phead);
	return 0;

free_out:
	kfree(phead);
	kfree(info);
	return ret;
}