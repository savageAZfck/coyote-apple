#include "nvme_pci_get_virt_boundary_shim.h"
static unsigned long nvme_pci_get_virt_boundary(struct nvme_ctrl *ctrl,
						bool is_admin)
{
	if (!nvme_ctrl_sgl_supported(ctrl) || is_admin)
		return NVME_CTRL_PAGE_SIZE - 1;
	return 0;
}