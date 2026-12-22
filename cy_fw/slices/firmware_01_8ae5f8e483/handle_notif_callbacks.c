#include "handle_notif_callbacks_shim.h"
static void handle_notif_callbacks(u64 bitmap, enum notify_type type)
{
	ffa_notifier_cb cb;
	void *cb_data;
	int notify_id;

	for (notify_id = 0; notify_id <= FFA_MAX_NOTIFICATIONS && bitmap;
	     notify_id++, bitmap >>= 1) {
		if (!(bitmap & 1))
			continue;

		scoped_guard(read_lock, &drv_info->notify_lock) {
			struct notifier_cb_info *cb_info;

			cb_info = notifier_hnode_get_by_type(notify_id, type);
			cb = cb_info ? cb_info->cb : NULL;
			cb_data = cb_info ? cb_info->cb_data : NULL;
		}

		if (cb)
			cb(notify_id, cb_data);
	}
}