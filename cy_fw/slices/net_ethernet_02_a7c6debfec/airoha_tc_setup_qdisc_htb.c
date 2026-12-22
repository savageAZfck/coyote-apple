#include "airoha_tc_setup_qdisc_htb_shim.h"
static int airoha_tc_setup_qdisc_htb(struct net_device *dev,
				     struct tc_htb_qopt_offload *opt)
{
	switch (opt->command) {
	case TC_HTB_CREATE:
		break;
	case TC_HTB_DESTROY:
		return airoha_tc_htb_destroy(dev);
	case TC_HTB_NODE_MODIFY:
		return airoha_tc_htb_modify_queue(dev, opt);
	case TC_HTB_LEAF_ALLOC_QUEUE:
		return airoha_tc_htb_alloc_leaf_queue(dev, opt);
	case TC_HTB_LEAF_DEL:
	case TC_HTB_LEAF_DEL_LAST:
	case TC_HTB_LEAF_DEL_LAST_FORCE:
		return airoha_tc_htb_delete_leaf_queue(dev, opt);
	case TC_HTB_LEAF_QUERY_QUEUE:
		return airoha_tc_get_htb_get_leaf_queue(dev, opt);
	default:
		return -EOPNOTSUPP;
	}

	return 0;
}