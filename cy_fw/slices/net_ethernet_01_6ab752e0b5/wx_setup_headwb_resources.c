#include "wx_setup_headwb_resources_shim.h"
static void wx_setup_headwb_resources(struct wx_ring *tx_ring)
{
	struct wx *wx = netdev_priv(tx_ring->netdev);

	if (!test_bit(WX_FLAG_TXHEAD_WB_ENABLED, wx->flags))
		return;

	if (!tx_ring->q_vector)
		return;

	tx_ring->headwb_mem = dma_alloc_coherent(tx_ring->dev,
						 sizeof(u32),
						 &tx_ring->headwb_dma,
						 GFP_KERNEL);
	if (!tx_ring->headwb_mem)
		dev_info(tx_ring->dev, "Allocate headwb memory failed, disable it\n");
}