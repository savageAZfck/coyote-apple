#include "rsu_async_get_spt_table_callback_shim.h"
static void rsu_async_get_spt_table_callback(struct device *dev,
					     struct stratix10_rsu_priv *priv,
					     struct stratix10_svc_cb_data *data)
{
	priv->spt0_address = *((unsigned long *)data->kaddr1);
	priv->spt1_address = *((unsigned long *)data->kaddr2);
}