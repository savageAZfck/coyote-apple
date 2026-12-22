#include "notif_get_and_handle_shim.h"
static void notif_get_and_handle(void *cb_data)
{
	int rc;
	u32 flags;
	struct ffa_drv_info *info = cb_data;
	struct ffa_notify_bitmaps bitmaps = { 0 };

	if (info->vm_id == 0) /* Non secure physical instance */
		flags = FFA_BITMAP_SECURE_ENABLE_MASK;
	else
		flags = FFA_BITMAP_ALL_ENABLE_MASK;

	rc = ffa_notification_get(flags, &bitmaps);
	if (rc) {
		pr_err("Failed to retrieve notifications with %d!\n", rc);
		return;
	}

	handle_fwk_notif_callbacks(SPM_FRAMEWORK_BITMAP(bitmaps.arch_map));
	handle_fwk_notif_callbacks(NS_HYP_FRAMEWORK_BITMAP(bitmaps.arch_map));
	handle_notif_callbacks(bitmaps.vm_map, NON_SECURE_VM);
	handle_notif_callbacks(bitmaps.sp_map, SECURE_PARTITION);
}