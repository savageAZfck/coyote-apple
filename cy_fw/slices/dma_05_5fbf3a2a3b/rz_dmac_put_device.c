#include "rz_dmac_put_device_shim.h"
static void rz_dmac_put_device(void *_dev)
{
	struct device *dev = _dev;

	put_device(dev);
}