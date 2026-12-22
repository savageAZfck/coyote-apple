#include "nvme_poll_irqdisable_shim.h"
static void nvme_poll_irqdisable(struct nvme_queue *nvmeq)
{
	struct pci_dev *pdev = to_pci_dev(nvmeq->dev->dev);
	int irq;

	WARN_ON_ONCE(test_bit(NVMEQ_POLLED, &nvmeq->flags));

	irq = pci_irq_vector(pdev, nvmeq->cq_vector);
	disable_irq(irq);
	spin_lock(&nvmeq->cq_poll_lock);
	nvme_poll_cq(nvmeq, NULL);
	spin_unlock(&nvmeq->cq_poll_lock);
	enable_irq(irq);
}