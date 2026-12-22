#include "rsu_send_async_msg_shim.h"
static int rsu_send_async_msg(struct device *dev, struct stratix10_rsu_priv *priv,
			      enum stratix10_svc_command_code command,
			      unsigned long arg,
			      rsu_async_callback callback)
{
	struct stratix10_svc_client_msg msg = {0};
	struct stratix10_svc_cb_data data = {0};
	struct completion completion;
	int status, index, ret;
	void *handle = NULL;

	msg.command = command;
	msg.arg[0] = arg;

	init_completion(&completion);

	for (index = 0; index < RSU_ASYNC_MSG_RETRY; index++) {
		status = stratix10_svc_async_send(priv->chan, &msg,
						  &handle, soc64_async_callback,
						  &completion);
		if (status == 0)
			break;
		dev_warn(dev, "Failed to send async message\n");
		msleep(RSU_RETRY_SLEEP_MS);
	}

	if (status && !handle) {
		dev_err(dev, "Failed to send async message\n");
		return -ETIMEDOUT;
	}

	ret = wait_for_completion_io_timeout(&completion, RSU_TIMEOUT);
	if (ret > 0)
		dev_dbg(dev, "Received async interrupt\n");
	else if (ret == 0)
		dev_dbg(dev, "Timeout occurred. Trying to poll the response\n");

	for (index = 0; index < RSU_ASYNC_MSG_RETRY; index++) {
		status = stratix10_svc_async_poll(priv->chan, handle, &data);
		if (status == -EAGAIN) {
			dev_dbg(dev, "Async message is still in progress\n");
		} else if (status < 0) {
			dev_alert(dev, "Failed to poll async message\n");
			ret = -ETIMEDOUT;
		} else if (status == 0) {
			ret = 0;
			break;
		}
		msleep(RSU_RETRY_SLEEP_MS);
	}

	if (ret) {
		dev_err(dev, "Failed to get async response\n");
		goto status_done;
	}

	if (data.status == 0) {
		ret = 0;
		if (callback)
			callback(dev, priv, &data);
	} else {
		dev_err(dev, "%s returned 0x%x from SDM\n", __func__,
			data.status);
		ret = -EFAULT;
	}

status_done:
	stratix10_svc_async_done(priv->chan, handle);
	return ret;
}