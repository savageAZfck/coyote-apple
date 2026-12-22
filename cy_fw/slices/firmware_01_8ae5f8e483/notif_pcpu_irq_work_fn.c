#include "notif_pcpu_irq_work_fn_shim.h"
static void notif_pcpu_irq_work_fn(struct work_struct *work)
{
	struct ffa_pcpu_irq *pcpu = container_of(work, struct ffa_pcpu_irq,
						 notif_pcpu_work);
	struct ffa_drv_info *info = pcpu->info;

	notif_get_and_handle(info);
}