#include "i801_disable_host_notify_shim.h"
static void i801_disable_host_notify(struct i801_priv *priv)
{
	if (!(priv->features & FEATURE_HOST_NOTIFY))
		return;

	iowrite8(priv->original_slvcmd, SMBSLVCMD(priv));
}