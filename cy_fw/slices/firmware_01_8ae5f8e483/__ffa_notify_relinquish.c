#include "__ffa_notify_relinquish_shim.h"
static int __ffa_notify_relinquish(struct ffa_device *dev, int notify_id,
				   bool is_framework)
{
	int rc;

	if (ffa_notifications_disabled())
		return -EOPNOTSUPP;

	if (notify_id >= FFA_MAX_NOTIFICATIONS)
		return -EINVAL;

	write_lock(&drv_info->notify_lock);

	rc = update_notifier_cb(dev, notify_id, NULL, is_framework);
	if (rc) {
		pr_err("Could not unregister notification callback\n");
		write_unlock(&drv_info->notify_lock);
		return rc;
	}

	if (!is_framework)
		rc = ffa_notification_unbind(dev->vm_id, BIT(notify_id));

	write_unlock(&drv_info->notify_lock);

	return rc;
}