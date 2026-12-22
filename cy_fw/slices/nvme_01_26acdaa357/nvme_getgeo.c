#include "nvme_getgeo_shim.h"
int nvme_getgeo(struct gendisk *disk, struct hd_geometry *geo)
{
	/* some standard values */
	geo->heads = 1 << 6;
	geo->sectors = 1 << 5;
	geo->cylinders = get_capacity(disk) >> 11;
	return 0;
}