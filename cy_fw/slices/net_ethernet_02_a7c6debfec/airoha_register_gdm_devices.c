#include "airoha_register_gdm_devices_shim.h"
static int airoha_register_gdm_devices(struct airoha_eth *eth)
{
	int i;

	for (i = 0; i < ARRAY_SIZE(eth->ports); i++) {
		struct airoha_gdm_port *port = eth->ports[i];
		int j;

		if (!port)
			continue;

		for (j = 0; j < ARRAY_SIZE(port->devs); j++) {
			struct airoha_gdm_dev *dev = port->devs[j];
			int err;

			if (!dev)
				continue;

			err = register_netdev(netdev_from_priv(dev));
			if (err)
				return err;
		}
	}

	set_bit(DEV_STATE_REGISTERED, &eth->state);

	return 0;
}