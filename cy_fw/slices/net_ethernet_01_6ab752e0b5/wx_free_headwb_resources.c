#include "wx_free_headwb_resources_shim.h"
static void wx_free_headwb_resources(struct wx_ring *tx_ring)
{
	if (!tx_ring->headwb_mem)
		return;

	dma_free_coherent(tx_ring->dev, sizeof(u32),
			  tx_ring->headwb_mem, tx_ring->headwb_dma);
	tx_ring->headwb_mem = NULL;
}