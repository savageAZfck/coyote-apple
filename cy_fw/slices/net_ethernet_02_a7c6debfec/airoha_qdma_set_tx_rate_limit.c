#include "airoha_qdma_set_tx_rate_limit_shim.h"
static int airoha_qdma_set_tx_rate_limit(struct net_device *netdev,
					 int channel, u32 rate,
					 u32 bucket_size)
{
	struct airoha_gdm_dev *dev = netdev_priv(netdev);
	int i, err;

	for (i = 0; i <= TRTCM_PEAK_MODE; i++) {
		err = airoha_qdma_set_trtcm_config(dev->qdma, channel,
						   REG_EGRESS_TRTCM_CFG, i,
						   !!rate, TRTCM_METER_MODE);
		if (err)
			return err;

		err = airoha_qdma_set_trtcm_token_bucket(dev->qdma, channel,
							 REG_EGRESS_TRTCM_CFG,
							 i, rate, bucket_size);
		if (err)
			return err;
	}

	return 0;
}