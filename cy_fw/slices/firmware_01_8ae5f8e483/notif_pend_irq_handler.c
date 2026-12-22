#include "notif_pend_irq_handler_shim.h"
static irqreturn_t notif_pend_irq_handler(int irq, void *irq_data)
{
	struct ffa_pcpu_irq *pcpu = irq_data;
	struct ffa_drv_info *info = pcpu->info;

	queue_work_on(smp_processor_id(), info->notif_pcpu_wq,
		      &pcpu->notif_pcpu_work);

	return IRQ_HANDLED;
}