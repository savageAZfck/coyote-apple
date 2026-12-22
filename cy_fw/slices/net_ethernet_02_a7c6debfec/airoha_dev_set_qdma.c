#include "airoha_dev_set_qdma_shim.h"
static void airoha_dev_set_qdma(struct airoha_gdm_dev *dev)
{
	struct net_device *netdev = netdev_from_priv(dev);
	struct airoha_eth *eth = dev->eth;
	int ppe_id;

	/* QDMA0 is used for lan ports while QDMA1 is used for WAN ports */
	dev->qdma = &eth->qdma[!airoha_is_lan_gdm_dev(dev)];
	netdev->irq = dev->qdma->irq_banks[0].irq;

	ppe_id = !airoha_is_lan_gdm_dev(dev) && airoha_ppe_is_enabled(eth, 1);
	airoha_ppe_set_cpu_port(dev, ppe_id, airoha_get_fe_port(dev));
}