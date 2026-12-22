#include "airoha_tc_htb_delete_leaf_queue_shim.h"
static int airoha_tc_htb_delete_leaf_queue(struct net_device *netdev,
					   struct tc_htb_qopt_offload *opt)
{
	u32 channel = TC_H_MIN(opt->classid) % AIROHA_NUM_QOS_CHANNELS;
	struct airoha_gdm_dev *dev = netdev_priv(netdev);

	if (!test_bit(channel, dev->qos_sq_bmap)) {
		NL_SET_ERR_MSG_MOD(opt->extack, "invalid queue id");
		return -EINVAL;
	}

	airoha_tc_remove_htb_queue(netdev, channel);

	return 0;
}