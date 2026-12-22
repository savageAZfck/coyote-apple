#include "ffa_sched_recv_irq_work_fn_shim.h"
static void ffa_sched_recv_irq_work_fn(struct work_struct *work)
{
	ffa_notification_info_get();
}