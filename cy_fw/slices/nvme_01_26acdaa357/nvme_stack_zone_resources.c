#include "nvme_stack_zone_resources_shim.h"
static void nvme_stack_zone_resources(struct queue_limits *t,
				      const struct queue_limits *b)
{
	t->max_open_zones = min_not_zero(t->max_open_zones, b->max_open_zones);
	t->max_active_zones =
		min_not_zero(t->max_active_zones, b->max_active_zones);
}