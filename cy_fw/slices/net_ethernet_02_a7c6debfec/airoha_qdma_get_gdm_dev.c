#include "airoha_qdma_get_gdm_dev_shim.h"
static struct airoha_gdm_dev *
airoha_qdma_get_gdm_dev(struct airoha_eth *eth, struct airoha_qdma_desc *desc)
{
	struct airoha_gdm_port *port;
	u16 p, d;

	if (eth->soc->ops.get_dev_from_sport(desc, &p, &d))
		return ERR_PTR(-ENODEV);

	if (p >= ARRAY_SIZE(eth->ports))
		return ERR_PTR(-ENODEV);

	port = eth->ports[p];
	if (!port)
		return ERR_PTR(-ENODEV);

	if (d >= ARRAY_SIZE(port->devs))
		return ERR_PTR(-ENODEV);

	return port->devs[d] ? port->devs[d] : ERR_PTR(-ENODEV);
}