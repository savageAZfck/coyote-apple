#include "airoha_qdma_cleanup_shim.h"
static void airoha_qdma_cleanup(struct airoha_eth *eth,
				struct airoha_qdma *qdma)
{
	int i;

	if (test_bit(DEV_STATE_INITIALIZED, &eth->state)) {
		u32 status;

		airoha_qdma_clear(qdma, REG_QDMA_GLOBAL_CFG,
				  GLOBAL_CFG_RX_DMA_EN_MASK);
		if (read_poll_timeout(airoha_qdma_rr, status,
				      !(status & GLOBAL_CFG_RX_DMA_BUSY_MASK),
				      USEC_PER_MSEC, 50 * USEC_PER_MSEC, true,
				      qdma, REG_QDMA_GLOBAL_CFG))
			dev_warn(eth->dev, "QDMA RX DMA busy timeout\n");
	}

	for (i = 0; i < ARRAY_SIZE(qdma->q_rx); i++) {
		if (!qdma->q_rx[i].ndesc)
			continue;

		netif_napi_del(&qdma->q_rx[i].napi);
		airoha_qdma_cleanup_rx_queue(&qdma->q_rx[i]);
		if (qdma->q_rx[i].page_pool) {
			page_pool_destroy(qdma->q_rx[i].page_pool);
			qdma->q_rx[i].page_pool = NULL;
		}
	}

	for (i = 0; i < ARRAY_SIZE(qdma->q_tx_irq); i++) {
		if (!qdma->q_tx_irq[i].size)
			continue;

		netif_napi_del(&qdma->q_tx_irq[i].napi);
	}

}