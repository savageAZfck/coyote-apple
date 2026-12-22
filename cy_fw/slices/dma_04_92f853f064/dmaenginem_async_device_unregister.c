#include "dmaenginem_async_device_unregister_shim.h"
static void dmaenginem_async_device_unregister(void *device)
{
	dma_async_device_unregister(device);
}