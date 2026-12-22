#include "airoha_qdma_set_chan_tx_sched_shim.h"
static int airoha_qdma_set_chan_tx_sched(struct net_device *netdev,
					 int channel, enum tx_sched_mode mode,
					 const u16 *weights, u8 n_weights)
{
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	int i;

	for (i = 0; i < AIROHA_NUM_QOS_QUEUES; i++)
		airoha_qdma_clear(dev->qdma, REG_QUEUE_CLOSE_CFG(channel),
				  TXQ_DISABLE_CHAN_QUEUE_MASK(channel, i));

	for (i = 0; i < n_weights; i++) {
		u32 status;
		int err;

		airoha_qdma_wr(dev->qdma, REG_TXWRR_WEIGHT_CFG,
			       TWRR_RW_CMD_MASK |
			       FIELD_PREP(TWRR_CHAN_IDX_MASK, channel) |
			       FIELD_PREP(TWRR_QUEUE_IDX_MASK, i) |
			       FIELD_PREP(TWRR_VALUE_MASK, weights[i]));
		err = read_poll_timeout(airoha_qdma_rr, status,
					status & TWRR_RW_CMD_DONE,
					USEC_PER_MSEC, 10 * USEC_PER_MSEC,
					true, dev->qdma, REG_TXWRR_WEIGHT_CFG);
		if (err)
			return err;
	}

	airoha_qdma_rmw(dev->qdma, REG_CHAN_QOS_MODE(channel >> 3),
			CHAN_QOS_MODE_MASK(channel),
			__field_prep(CHAN_QOS_MODE_MASK(channel), mode));

	return 0;
}