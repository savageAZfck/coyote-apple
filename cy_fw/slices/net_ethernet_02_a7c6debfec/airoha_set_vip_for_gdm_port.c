#include "airoha_set_vip_for_gdm_port_shim.h"
static int airoha_set_vip_for_gdm_port(struct airoha_gdm_dev *dev, bool enable)
{
	struct airoha_gdm_port *port = dev->port;
	struct airoha_eth *eth = dev->eth;
	u32 vip_port;

	vip_port = eth->soc->ops.get_vip_port(port, dev->nbq);
	if (enable) {
		airoha_fe_set(eth, REG_FE_VIP_PORT_EN, vip_port);
		airoha_fe_set(eth, REG_FE_IFC_PORT_EN, vip_port);
	} else {
		airoha_fe_clear(eth, REG_FE_VIP_PORT_EN, vip_port);
		airoha_fe_clear(eth, REG_FE_IFC_PORT_EN, vip_port);
	}

	return 0;
}