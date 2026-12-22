#include "ffa_setup_partitions_shim.h"
static int ffa_setup_partitions(void)
{
	int count, idx, ret;
	struct ffa_device *ffa_dev;
	struct ffa_partition_info *pbuf, *tpbuf;

	if (!FFA_PART_INFO_HAS_UUID_IN_RESP(drv_info->version)) {
		ret = bus_register_notifier(&ffa_bus_type, &ffa_bus_nb);
		if (ret)
			pr_err("Failed to register FF-A bus notifiers\n");
		else
			drv_info->bus_notifier_registered = true;
	}

	count = ffa_partition_probe(&uuid_null, &pbuf);
	if (count <= 0) {
		pr_info("%s: No partitions found, error %d\n", __func__, count);
		ffa_bus_notifier_unregister();
		return -EINVAL;
	}

	xa_init(&drv_info->partition_info);
	for (idx = 0, tpbuf = pbuf; idx < count; idx++, tpbuf++) {
		/* Note that if the UUID will be uuid_null, that will require
		 * ffa_bus_notifier() to find the UUID of this partition id
		 * with help of ffa_device_match_uuid(). FF-A v1.1 and above
		 * provides UUID here for each partition as part of the
		 * discovery API and the same is passed.
		 */
		ffa_dev = ffa_device_register(tpbuf, &ffa_drv_ops,
					      &ffa_pdev->dev);
		if (!ffa_dev) {
			pr_err("%s: failed to register partition ID 0x%x\n",
			       __func__, tpbuf->id);
			continue;
		}

		if (FFA_PART_INFO_HAS_EXEC_STATE_IN_RESP(drv_info->version) &&
		    !(tpbuf->properties & FFA_PARTITION_AARCH64_EXEC))
			ffa_mode_32bit_set(ffa_dev);

		if (ffa_xa_add_partition_info(ffa_dev)) {
			ffa_device_unregister(ffa_dev);
			continue;
		}
	}

	kfree(pbuf);

	/*
	 * Check if the host is already added as part of partition info
	 * No multiple UUID possible for the host, so just checking if
	 * there is an entry will suffice
	 */
	if (xa_load(&drv_info->partition_info, drv_info->vm_id))
		return 0;

	/* Allocate for the host */
	ret = ffa_setup_host_partition(drv_info->vm_id);
	if (ret)
		ffa_partitions_cleanup();

	return ret;
}