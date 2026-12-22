#include "airoha_update_hw_stats_shim.h"
static void airoha_update_hw_stats(struct airoha_gdm_dev *dev)
{
	struct airoha_gdm_port *port = dev->port;
	int i;

	spin_lock(&port->stats_lock);

	for (i = 0; i < ARRAY_SIZE(port->devs); i++) {
		if (port->devs[i])
			airoha_dev_get_hw_stats(port->devs[i]);
	}

	/* Reset MIB counters */
	airoha_fe_set(dev->eth, REG_FE_GDM_MIB_CLEAR(port->id),
		      FE_GDM_MIB_RX_CLEAR_MASK | FE_GDM_MIB_TX_CLEAR_MASK);

	spin_unlock(&port->stats_lock);
}