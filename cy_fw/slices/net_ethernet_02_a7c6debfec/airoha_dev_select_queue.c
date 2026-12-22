#include "airoha_dev_select_queue_shim.h"
static u16 airoha_dev_select_queue(struct net_device *netdev,
				   struct sk_buff *skb,
				   struct net_device *sb_dev)
{
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	struct airoha_gdm_port *port = dev->port;
	int queue, channel;

	/* For dsa device select QoS channel according to the dsa user port
	 * index, rely on port id otherwise. Select QoS queue based on the
	 * skb priority.
	 */
	channel = netdev_uses_dsa(netdev) ? skb_get_queue_mapping(skb) : port->id;
	channel = channel % AIROHA_NUM_QOS_CHANNELS;
	queue = skb->priority % AIROHA_NUM_QOS_QUEUES;
	queue = channel * AIROHA_NUM_QOS_QUEUES + queue;

	return queue < netdev->num_tx_queues ? queue : 0;
}