#include "virtio_mmio_init_shim.h"
static int __init virtio_mmio_init(void)
{
	return platform_driver_register(&virtio_mmio_driver);
}