#include "i801_get_block_len_shim.h"
static int i801_get_block_len(struct i801_priv *priv)
{
	u8 len = ioread8(SMBHSTDAT0(priv));

	if (len < 1 || len > I2C_SMBUS_BLOCK_MAX) {
		pci_err(priv->pci_dev, "Illegal SMBus block read size %u\n", len);
		return -EPROTO;
	}

	return len;
}