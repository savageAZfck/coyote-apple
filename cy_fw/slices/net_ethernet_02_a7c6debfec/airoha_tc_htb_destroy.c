#include "airoha_tc_htb_destroy_shim.h"
static int airoha_tc_htb_destroy(struct net_device *netdev)
{
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	int q;

	for_each_set_bit(q, dev->qos_sq_bmap, AIROHA_NUM_QOS_CHANNELS)
		airoha_tc_remove_htb_queue(netdev, q);

	return 0;
}