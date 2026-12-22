#include "devm_apple_nvme_mempool_destroy_shim.h"
static void devm_apple_nvme_mempool_destroy(void *data)
{
	mempool_destroy(data);
}