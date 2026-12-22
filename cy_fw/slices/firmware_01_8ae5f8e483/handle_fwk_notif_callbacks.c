#include "handle_fwk_notif_callbacks_shim.h"
static void handle_fwk_notif_callbacks(u32 bitmap)
{
	void *buf;
	uuid_t uuid;
	void *fwk_cb_data;
	int notify_id = 0, target;
	ffa_fwk_notifier_cb fwk_cb;
	struct ffa_indirect_msg_hdr *msg;
	size_t min_offset = offsetof(struct ffa_indirect_msg_hdr, uuid);

	/* Only one framework notification defined and supported for now */
	if (!(bitmap & FRAMEWORK_NOTIFY_RX_BUFFER_FULL))
		return;

	scoped_guard(mutex, &drv_info->rx_lock) {
		u32 offset, size;

		msg = drv_info->rx_buffer;
		offset = msg->offset;
		size = msg->size;

		if (!size || (offset != min_offset && offset < sizeof(*msg)) ||
		    offset > drv_info->rxtx_bufsz ||
		    size > drv_info->rxtx_bufsz - offset) {
			pr_err("invalid framework notification message\n");
			ffa_rx_release();
			return;
		}

		buf = kmemdup((void *)msg + offset, size, GFP_KERNEL);
		if (!buf) {
			ffa_rx_release();
			return;
		}

		target = SENDER_ID(msg->send_recv_id);
		if (offset >= sizeof(*msg))
			uuid_copy(&uuid, &msg->uuid);
		else
			uuid_copy(&uuid, &uuid_null);
		ffa_rx_release();
	}

	scoped_guard(read_lock, &drv_info->notify_lock) {
		struct notifier_cb_info *cb_info;

		cb_info = notifier_hnode_get_by_vmid_uuid(notify_id, target,
							  &uuid);
		fwk_cb = cb_info ? cb_info->fwk_cb : NULL;
		fwk_cb_data = cb_info ? cb_info->cb_data : NULL;
	}

	if (fwk_cb)
		fwk_cb(notify_id, fwk_cb_data, buf);
	kfree(buf);
}