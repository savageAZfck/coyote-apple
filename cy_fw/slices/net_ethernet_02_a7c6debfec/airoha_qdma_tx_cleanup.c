#include "airoha_qdma_tx_cleanup_shim.h"
static void airoha_qdma_tx_cleanup(struct airoha_qdma *qdma)
{
	u32 status;
	int i;

	airoha_qdma_clear(qdma, REG_QDMA_GLOBAL_CFG,
			  GLOBAL_CFG_TX_DMA_EN_MASK);
	if (read_poll_timeout(airoha_qdma_rr, status,
			      !(status & GLOBAL_CFG_TX_DMA_BUSY_MASK),
			      USEC_PER_MSEC, 50 * USEC_PER_MSEC, true,
			      qdma, REG_QDMA_GLOBAL_CFG))
		dev_warn(qdma->eth->dev, "QDMA TX DMA busy timeout\n");

	for (i = 0; i < ARRAY_SIZE(qdma->q_tx); i++) {
		struct airoha_queue *q = &qdma->q_tx[i];
		u16 index = 0;
		int j;

		if (!q->ndesc)
			continue;

		spin_lock_bh(&q->lock);

		q->flushing = true;
		for (j = 0; j < q->ndesc; j++) {
			struct airoha_queue_entry *e = &q->entry[j];
			struct airoha_qdma_desc *desc = &q->desc[j];
			struct sk_buff *skb = e->skb;

			if (e->dma_type == AIROHA_DMA_UNMAPPED)
				continue;

			airoha_unmap_xmit_buf(qdma->eth, e);
			list_add_tail(&e->list, &q->tx_list);

			WRITE_ONCE(desc->ctrl, 0);
			WRITE_ONCE(desc->addr, 0);
			WRITE_ONCE(desc->data, 0);
			WRITE_ONCE(desc->msg0, 0);
			WRITE_ONCE(desc->msg1, 0);
			WRITE_ONCE(desc->msg2, 0);

			if (skb) {
				struct netdev_queue *txq;

				txq = skb_get_tx_queue(skb->dev, skb);
				netdev_tx_completed_queue(txq, 1, skb->len);
				dev_kfree_skb_any(skb);
				e->skb = NULL;
			}

			q->queued--;
		}

		if (!list_empty(&q->tx_list)) {
			struct airoha_queue_entry *e;

			e = list_first_entry(&q->tx_list,
					     struct airoha_queue_entry, list);
			index = e - q->entry;
		}
		airoha_qdma_rmw(qdma, REG_TX_CPU_IDX(i), TX_RING_CPU_IDX_MASK,
				FIELD_PREP(TX_RING_CPU_IDX_MASK, index));
		airoha_qdma_rmw(qdma, REG_TX_DMA_IDX(i), TX_RING_DMA_IDX_MASK,
				FIELD_PREP(TX_RING_DMA_IDX_MASK, index));

		spin_unlock_bh(&q->lock);
	}
}