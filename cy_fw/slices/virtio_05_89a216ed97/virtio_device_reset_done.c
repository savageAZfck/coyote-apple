#include "virtio_device_reset_done_shim.h"
int virtio_device_reset_done(struct virtio_device *dev)
{
	struct virtio_driver *drv = drv_to_virtio(dev->dev.driver);

	if (!drv || !drv->reset_done)
		return -EOPNOTSUPP;

	return virtio_device_restore_priv(dev, false);
}