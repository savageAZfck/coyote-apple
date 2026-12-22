#include "i801_check_and_clear_pec_error_shim.h"
static int i801_check_and_clear_pec_error(struct i801_priv *priv)
{
	u8 status;

	if (!(priv->features & FEATURE_SMBUS_PEC))
		return 0;

	status = ioread8(SMBAUXSTS(priv)) & SMBAUXSTS_CRCE;
	if (status) {
		iowrite8(status, SMBAUXSTS(priv));
		return -EBADMSG;
	}

	return 0;
}