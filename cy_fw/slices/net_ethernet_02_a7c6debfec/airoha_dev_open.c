#include "airoha_dev_open_shim.h"
static int airoha_dev_open(struct net_device *netdev)
{
	int err, len = ETH_HLEN + netdev->mtu + ETH_FCS_LEN;
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	struct airoha_gdm_port *port = dev->port;
	u32 cur_len, pse_port = FE_PSE_PORT_PPE1;
	struct airoha_qdma *qdma = dev->qdma;

	netif_tx_start_all_queues(netdev);
	err = airoha_set_vip_for_gdm_port(dev, true);
	if (err)
		return err;

	if (netdev_uses_dsa(netdev))
		airoha_fe_set(qdma->eth, REG_GDM_INGRESS_CFG(port->id),
			      GDM_STAG_EN_MASK);
	else
		airoha_fe_clear(qdma->eth, REG_GDM_INGRESS_CFG(port->id),
				GDM_STAG_EN_MASK);

	cur_len = airoha_fe_get(qdma->eth, REG_GDM_LEN_CFG(port->id),
				GDM_LONG_LEN_MASK);
	if (!port->users || len > cur_len) {
		/* Opening a sibling net_device with a larger MTU updates the
		 * MTU of already running devices. This is required to allow
		 * multiple net_devices with different MTUs to share the same
		 * GDM port.
		 */
		airoha_fe_rmw(qdma->eth, REG_GDM_LEN_CFG(port->id),
			      GDM_SHORT_LEN_MASK | GDM_LONG_LEN_MASK,
			      FIELD_PREP(GDM_SHORT_LEN_MASK, 60) |
			      FIELD_PREP(GDM_LONG_LEN_MASK, len));
	}
	port->users++;

	if (!airoha_is_lan_gdm_dev(dev) &&
	    airoha_ppe_is_enabled(qdma->eth, 1))
		pse_port = FE_PSE_PORT_PPE2;
	airoha_set_gdm_port_fwd_cfg(qdma->eth, REG_GDM_FWD_CFG(port->id),
				    pse_port);

	return 0;
}