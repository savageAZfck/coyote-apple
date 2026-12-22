#include "i801_restore_regs_shim.h"
static void i801_restore_regs(struct i801_priv *priv)
{
	iowrite8(priv->original_hstcnt, SMBHSTCNT(priv));
	pci_write_config_byte(priv->pci_dev, SMBHSTCFG, priv->original_hstcfg);
}