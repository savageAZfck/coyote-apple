#include "unregister_virtio_driver_shim.h"
void unregister_virtio_driver(struct virtio_driver *driver)
{
	driver_unregister(&driver->driver);
}