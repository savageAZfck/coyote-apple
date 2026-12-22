#include "wx_acquire_msix_vectors_shim.h"
static int wx_acquire_msix_vectors(struct wx *wx)
{
	struct irq_affinity affd = { .post_vectors = 1 };
	int nvecs, i;

	/* We start by asking for one vector per queue pair */
	nvecs = max(wx->num_rx_queues, wx->num_tx_queues);
	nvecs = min_t(int, nvecs, num_online_cpus());
	nvecs = min_t(int, nvecs, wx->mac.max_msix_vectors);

	wx->msix_q_entries = kzalloc_objs(struct msix_entry, nvecs);
	if (!wx->msix_q_entries)
		return -ENOMEM;

	/* One for non-queue interrupts */
	nvecs += 1;

	wx->msix_entry = kzalloc_objs(struct msix_entry, 1);
	if (!wx->msix_entry) {
		kfree(wx->msix_q_entries);
		wx->msix_q_entries = NULL;
		return -ENOMEM;
	}

	nvecs = pci_alloc_irq_vectors_affinity(wx->pdev, nvecs,
					       nvecs,
					       PCI_IRQ_MSIX | PCI_IRQ_AFFINITY,
					       &affd);
	if (nvecs < 0) {
		wx_err(wx, "Failed to allocate MSI-X interrupts. Err: %d\n", nvecs);
		kfree(wx->msix_q_entries);
		wx->msix_q_entries = NULL;
		kfree(wx->msix_entry);
		wx->msix_entry = NULL;
		return nvecs;
	}

	nvecs -= 1;
	for (i = 0; i < nvecs; i++) {
		wx->msix_q_entries[i].entry = i;
		wx->msix_q_entries[i].vector = pci_irq_vector(wx->pdev, i);
	}

	wx->num_q_vectors = nvecs;

	wx->msix_entry->entry = nvecs;
	wx->msix_entry->vector = pci_irq_vector(wx->pdev, nvecs);

	if (test_bit(WX_FLAG_IRQ_VECTOR_SHARED, wx->flags)) {
		wx->msix_entry->entry = 0;
		wx->msix_entry->vector = pci_irq_vector(wx->pdev, 0);
		wx->msix_q_entries[0].entry = 0;
		wx->msix_q_entries[0].vector = pci_irq_vector(wx->pdev, 1);
	}

	return 0;
}