#include "virtio_pci_reset_prepare_shim.h"
static void virtio_pci_reset_prepare(struct pci_dev *pci_dev)
{
	struct virtio_pci_device *vp_dev = pci_get_drvdata(pci_dev);
	int ret = 0;

	ret = virtio_device_reset_prepare(&vp_dev->vdev);
	if (ret) {
		if (ret != -EOPNOTSUPP)
			dev_warn(&pci_dev->dev, "Reset prepare failure: %d",
				 ret);
		return;
	}

	if (pci_is_enabled(pci_dev))
		pci_disable_device(pci_dev);
}