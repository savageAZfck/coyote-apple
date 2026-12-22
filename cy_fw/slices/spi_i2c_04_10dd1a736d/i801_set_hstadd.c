#include "i801_set_hstadd_shim.h"
static void i801_set_hstadd(struct i801_priv *priv, u8 addr, char read_write)
{
	iowrite8((addr << 1) | (read_write & 0x01), SMBHSTADD(priv));
}