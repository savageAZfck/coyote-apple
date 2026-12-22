#include "airoha_tc_htb_modify_queue_shim.h"
static int airoha_tc_htb_modify_queue(struct net_device *dev,
				      struct tc_htb_qopt_offload *opt)
{
	u32 channel = TC_H_MIN(opt->classid) % AIROHA_NUM_QOS_CHANNELS;
	u32 rate = div_u64(opt->rate, 1000) << 3; /* kbps */
	int err;

	if (opt->parent_classid != TC_HTB_CLASSID_ROOT) {
		NL_SET_ERR_MSG_MOD(opt->extack, "invalid parent classid");
		return -EINVAL;
	}

	err = airoha_qdma_set_tx_rate_limit(dev, channel, rate, opt->quantum);
	if (err)
		NL_SET_ERR_MSG_MOD(opt->extack,
				   "failed configuring htb offload");

	return err;
}