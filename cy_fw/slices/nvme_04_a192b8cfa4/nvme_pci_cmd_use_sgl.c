#include "nvme_pci_cmd_use_sgl_shim.h"
static inline bool nvme_pci_cmd_use_sgl(struct nvme_command *cmd)
{
	return cmd->common.flags &
		(NVME_CMD_SGL_METABUF | NVME_CMD_SGL_METASEG);
}