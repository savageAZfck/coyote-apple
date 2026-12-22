#include "is_virtio_device_shim.h"
bool is_virtio_device(struct device *dev)
{
	return dev->bus == &virtio_bus;
}