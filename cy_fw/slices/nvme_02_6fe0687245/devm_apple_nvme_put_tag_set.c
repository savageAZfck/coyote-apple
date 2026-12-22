#include "devm_apple_nvme_put_tag_set_shim.h"
static void devm_apple_nvme_put_tag_set(void *data)
{
	blk_mq_free_tag_set(data);
}