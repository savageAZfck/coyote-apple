#include "airoha_dev_stop_shim.h"
static int airoha_dev_stop(struct net_device *netdev)
{
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	struct airoha_gdm_port *port = dev->port;
	struct airoha_qdma *qdma = dev->qdma;

	netif_tx_disable(netdev);
	airoha_set_vip_for_gdm_port(dev, false);

	if (--port->users)
		airoha_set_port_mtu(dev->eth, port);
	else
		airoha_set_gdm_port_fwd_cfg(qdma->eth,
					    REG_GDM_FWD_CFG(port->id),
					    FE_PSE_PORT_DROP);
	return 0;
}