#include "airoha_dev_xmit_shim.h"
static netdev_tx_t airoha_dev_xmit(struct sk_buff *skb,
				   struct net_device *netdev)
{
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	struct airoha_qdma *qdma = dev->qdma;
	u32 nr_frags, tag, msg0, msg1, len;
	struct airoha_queue_entry *e;
	struct netdev_queue *txq;
	struct airoha_queue *q;
	LIST_HEAD(tx_list);
	dma_addr_t addr;
	int i = 0, qid;
	u16 index;
	u8 fport;

	qid = airoha_qdma_get_txq(qdma, skb_get_queue_mapping(skb));
	tag = airoha_get_dsa_tag(skb, netdev);

	msg0 = FIELD_PREP(QDMA_ETH_TXMSG_CHAN_MASK,
			  qid / AIROHA_NUM_QOS_QUEUES) |
	       FIELD_PREP(QDMA_ETH_TXMSG_QUEUE_MASK,
			  qid % AIROHA_NUM_QOS_QUEUES) |
	       FIELD_PREP(QDMA_ETH_TXMSG_SP_TAG_MASK, tag);
	if (skb->ip_summed == CHECKSUM_PARTIAL)
		msg0 |= FIELD_PREP(QDMA_ETH_TXMSG_TCO_MASK, 1) |
			FIELD_PREP(QDMA_ETH_TXMSG_UCO_MASK, 1) |
			FIELD_PREP(QDMA_ETH_TXMSG_ICO_MASK, 1);

	/* TSO: fill MSS info in tcp checksum field */
	if (skb_is_gso(skb)) {
		if (skb_cow_head(skb, 0))
			goto error;

		if (skb_shinfo(skb)->gso_type & (SKB_GSO_TCPV4 |
						 SKB_GSO_TCPV6)) {
			__be16 csum = cpu_to_be16(skb_shinfo(skb)->gso_size);

			tcp_hdr(skb)->check = (__force __sum16)csum;
			msg0 |= FIELD_PREP(QDMA_ETH_TXMSG_TSO_MASK, 1);
		}
	}

	fport = airoha_get_fe_port(dev);
	msg1 = FIELD_PREP(QDMA_ETH_TXMSG_NBOQ_MASK, dev->nbq) |
	       FIELD_PREP(QDMA_ETH_TXMSG_FPORT_MASK, fport) |
	       FIELD_PREP(QDMA_ETH_TXMSG_METER_MASK, 0x7f);

	q = &qdma->q_tx[qid];
	if (WARN_ON_ONCE(!q->ndesc))
		goto error;

	spin_lock_bh(&q->lock);

	if (q->flushing)
		goto error_unlock;

	txq = skb_get_tx_queue(netdev, skb);
	nr_frags = 1 + skb_shinfo(skb)->nr_frags;

	if (q->queued + nr_frags >= q->ndesc) {
		/* not enough space in the queue */
		netif_tx_stop_queue(txq);
		q->txq_stopped = true;
		spin_unlock_bh(&q->lock);
		return NETDEV_TX_BUSY;
	}

	e = list_first_entry(&q->tx_list, struct airoha_queue_entry,
			     list);
	len = skb_headlen(skb);
	addr = dma_map_single(netdev->dev.parent, skb->data, len,
			      DMA_TO_DEVICE);
	if (unlikely(dma_mapping_error(netdev->dev.parent, addr)))
		goto error_unlock;

	e->dma_type = AIROHA_DMA_MAP_SINGLE;
	index = e - q->entry;

	while (true) {
		struct airoha_qdma_desc *desc = &q->desc[index];
		skb_frag_t *frag = &skb_shinfo(skb)->frags[i];
		u32 val;

		list_move_tail(&e->list, &tx_list);
		e->skb = i == nr_frags - 1 ? skb : NULL;
		e->dma_addr = addr;
		e->dma_len = len;

		e = list_first_entry(&q->tx_list, struct airoha_queue_entry,
				     list);
		index = e - q->entry;

		val = FIELD_PREP(QDMA_DESC_LEN_MASK, len);
		if (i < nr_frags - 1)
			val |= FIELD_PREP(QDMA_DESC_MORE_MASK, 1);
		WRITE_ONCE(desc->ctrl, cpu_to_le32(val));
		WRITE_ONCE(desc->addr, cpu_to_le32(addr));
		val = FIELD_PREP(QDMA_DESC_NEXT_ID_MASK, index);
		WRITE_ONCE(desc->data, cpu_to_le32(val));
		WRITE_ONCE(desc->msg0, cpu_to_le32(msg0));
		WRITE_ONCE(desc->msg1, cpu_to_le32(msg1));
		WRITE_ONCE(desc->msg2, cpu_to_le32(0xffff));

		if (++i == nr_frags)
			break;

		len = skb_frag_size(frag);
		addr = skb_frag_dma_map(netdev->dev.parent, frag, 0, len,
					DMA_TO_DEVICE);
		if (unlikely(dma_mapping_error(netdev->dev.parent, addr)))
			goto error_unmap;

		e->dma_type = AIROHA_DMA_MAP_PAGE;
	}
	q->queued += i;

	skb_tx_timestamp(skb);
	netdev_tx_sent_queue(txq, skb->len);
	if (q->ndesc - q->queued < q->free_thr) {
		netif_tx_stop_queue(txq);
		q->txq_stopped = true;
	}

	if (netif_xmit_stopped(txq) || !netdev_xmit_more())
		airoha_qdma_rmw(qdma, REG_TX_CPU_IDX(qid),
				TX_RING_CPU_IDX_MASK,
				FIELD_PREP(TX_RING_CPU_IDX_MASK, index));

	spin_unlock_bh(&q->lock);

	return NETDEV_TX_OK;

error_unmap:
	list_for_each_entry(e, &tx_list, list)
		airoha_unmap_xmit_buf(dev->eth, e);
	list_splice(&tx_list, &q->tx_list);
error_unlock:
	spin_unlock_bh(&q->lock);
error:
	dev_kfree_skb_any(skb);
	netdev->stats.tx_dropped++;

	return NETDEV_TX_OK;
}