#include "max_retry_show_shim.h"
static ssize_t max_retry_show(struct device *dev,
			      struct device_attribute *attr, char *buf)
{
	struct stratix10_rsu_priv *priv = dev_get_drvdata(dev);

	if (!priv)
		return -ENODEV;

	return sysfs_emit(buf, "0x%08x\n", priv->max_retry);
}