#include "ffa_setup_host_partition_shim.h"
static int ffa_setup_host_partition(int vm_id)
{
	struct ffa_partition_info buf = { 0 };
	struct ffa_device *ffa_dev;
	int ret;

	buf.id = vm_id;
	ffa_dev = ffa_device_register(&buf, &ffa_drv_ops, &ffa_pdev->dev);
	if (!ffa_dev) {
		pr_err("%s: failed to register host partition ID 0x%x\n",
		       __func__, vm_id);
		return -EINVAL;
	}

	ret = ffa_xa_add_partition_info(ffa_dev);
	if (ret)
		return ret;

	if (ffa_notifications_disabled())
		return 0;

	ret = ffa_sched_recv_cb_update(ffa_dev, ffa_self_notif_handle,
				       drv_info, true);
	if (ret)
		pr_info("Failed to register driver sched callback %d\n", ret);

	return ret;
}