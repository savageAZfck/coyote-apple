#include "virtio_device_restore_shim.h"
int virtio_device_restore(struct virtio_device *dev)
{
	return virtio_device_restore_priv(dev, true);
}