#include "virtio_pci_reset_done_shim.h"
static void virtio_pci_reset_done(struct pci_dev *pci_dev)
{
	struct virtio_pci_device *vp_dev = pci_get_drvdata(pci_dev);
	int ret;

	if (pci_is_enabled(pci_dev))
		return;

	ret = pci_enable_device(pci_dev);
	if (!ret) {
		pci_set_master(pci_dev);
		ret = virtio_device_reset_done(&vp_dev->vdev);
	}

	if (ret && ret != -EOPNOTSUPP)
		dev_warn(&pci_dev->dev, "Reset done failure: %d", ret);
}