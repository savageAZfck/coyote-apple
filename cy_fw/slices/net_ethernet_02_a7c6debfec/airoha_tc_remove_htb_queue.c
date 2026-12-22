#include "airoha_tc_remove_htb_queue_shim.h"
static void airoha_tc_remove_htb_queue(struct net_device *netdev, int queue)
{
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	int num_tx_queues = AIROHA_NUM_TX_RING;
	struct airoha_qdma *qdma = dev->qdma;

	airoha_qdma_set_tx_rate_limit(netdev, queue, 0, 0);

	clear_bit(queue, qdma->qos_channel_map);
	clear_bit(queue, dev->qos_sq_bmap);

	if (!bitmap_empty(dev->qos_sq_bmap, AIROHA_NUM_QOS_CHANNELS))
		num_tx_queues += find_last_bit(dev->qos_sq_bmap,
					       AIROHA_NUM_QOS_CHANNELS) + 1;
	netif_set_real_num_tx_queues(netdev, num_tx_queues);
}