#include "nvme_release_shim.h"
static void nvme_release(struct gendisk *disk)
{
	nvme_ns_release(disk->private_data);
}