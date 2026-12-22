#include "detect_dynamic_quirks_shim.h"
static struct quirk_entry *detect_dynamic_quirks(struct pci_dev *pdev)
{
	int i;

	for (i = 0; i < nvme_pci_quirk_count; i++)
		if (pdev->vendor == nvme_pci_quirk_list[i].vendor_id &&
		    pdev->device == nvme_pci_quirk_list[i].dev_id)
			return &nvme_pci_quirk_list[i];

	return NULL;
}