#include "airoha_qdma_get_tx_ets_stats_shim.h"
static int airoha_qdma_get_tx_ets_stats(struct net_device *netdev, int channel,
					struct tc_ets_qopt_offload *opt)
{
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	struct airoha_qdma *qdma = dev->qdma;

	u64 cpu_tx_packets = airoha_qdma_rr(qdma, REG_CNTR_VAL(channel << 1));
	u64 fwd_tx_packets = airoha_qdma_rr(qdma,
					    REG_CNTR_VAL((channel << 1) + 1));
	u64 tx_packets = (cpu_tx_packets - dev->cpu_tx_packets) +
			 (fwd_tx_packets - dev->fwd_tx_packets);

	_bstats_update(opt->stats.bstats, 0, tx_packets);
	dev->cpu_tx_packets = cpu_tx_packets;
	dev->fwd_tx_packets = fwd_tx_packets;

	return 0;
}