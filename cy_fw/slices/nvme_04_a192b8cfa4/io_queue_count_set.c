#include "io_queue_count_set_shim.h"
static int io_queue_count_set(const char *val, const struct kernel_param *kp)
{
	unsigned int n;
	int ret;

	ret = kstrtouint(val, 10, &n);
	if (ret != 0 || n > blk_mq_num_possible_queues(0))
		return -EINVAL;
	return param_set_uint(val, kp);
}