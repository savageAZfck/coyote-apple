#include "nvme_pci_cmd_use_meta_sgl_shim.h"
static inline bool nvme_pci_cmd_use_meta_sgl(struct nvme_command *cmd)
{
	return (cmd->common.flags & NVME_CMD_SGL_ALL) == NVME_CMD_SGL_METASEG;
}