#include "nvme_pci_first_desc_dma_addr_shim.h"
static inline dma_addr_t nvme_pci_first_desc_dma_addr(struct nvme_command *cmd)
{
	if (nvme_pci_cmd_use_sgl(cmd))
		return le64_to_cpu(cmd->common.dptr.sgl.addr);
	return le64_to_cpu(cmd->common.dptr.prp2);
}