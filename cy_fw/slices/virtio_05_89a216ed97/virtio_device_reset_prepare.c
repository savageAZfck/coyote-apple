#include "virtio_device_reset_prepare_shim.h"
int virtio_device_reset_prepare(struct virtio_device *dev)
{
	struct virtio_driver *drv = drv_to_virtio(dev->dev.driver);
	int ret;

	if (!drv || !drv->reset_prepare)
		return -EOPNOTSUPP;

	virtio_config_core_disable(dev);

	dev->failed = dev->config->get_status(dev) & VIRTIO_CONFIG_S_FAILED;

	ret = drv->reset_prepare(dev);
	if (ret) {
		virtio_config_core_enable(dev);
		return ret;
	}

	return 0;
}