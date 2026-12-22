#include "ffa_partitions_cleanup_shim.h"
static void ffa_partitions_cleanup(void)
{
	struct list_head *phead;
	unsigned long idx;

	ffa_bus_notifier_unregister();

	/* Clean up/free all registered devices */
	ffa_devices_unregister();

	xa_for_each(&drv_info->partition_info, idx, phead) {
		struct ffa_dev_part_info *info, *tmp;

		xa_erase(&drv_info->partition_info, idx);
		list_for_each_entry_safe(info, tmp, phead, node) {
			list_del(&info->node);
			kfree(info);
		}
		kfree(phead);
	}

	xa_destroy(&drv_info->partition_info);
}