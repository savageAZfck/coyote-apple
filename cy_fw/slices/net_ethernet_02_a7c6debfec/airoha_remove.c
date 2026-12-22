#include "airoha_remove_shim.h"
static void airoha_remove(struct platform_device *pdev)
{
	struct airoha_eth *eth = platform_get_drvdata(pdev);
	int i;

	for (i = 0; i < ARRAY_SIZE(eth->qdma); i++) {
		airoha_qdma_stop_napi(&eth->qdma[i]);
		airoha_qdma_tx_cleanup(&eth->qdma[i]);
	}

	for (i = 0; i < ARRAY_SIZE(eth->ports); i++) {
		struct airoha_gdm_port *port = eth->ports[i];
		int j;

		if (!port)
			continue;

		for (j = 0; j < ARRAY_SIZE(port->devs); j++) {
			struct airoha_gdm_dev *dev = port->devs[j];
			struct net_device *netdev;

			if (!dev)
				continue;

			netdev = netdev_from_priv(dev);
			unregister_netdev(netdev);
			of_node_put(netdev->dev.of_node);
		}
		airoha_metadata_dst_free(port);
	}
	airoha_hw_cleanup(eth);

	free_netdev(eth->napi_dev);
	platform_set_drvdata(pdev, NULL);
}