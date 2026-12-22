#include "nvme_report_zones_shim.h"
static int nvme_report_zones(struct gendisk *disk, sector_t sector,
		unsigned int nr_zones, struct blk_report_zones_args *args)
{
	return nvme_ns_report_zones(disk->private_data, sector, nr_zones, args);
}