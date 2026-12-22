#include "sdhci_msm_ice_generate_key_shim.h"
static int sdhci_msm_ice_generate_key(struct blk_crypto_profile *profile,
				      u8 lt_key[BLK_CRYPTO_MAX_HW_WRAPPED_KEY_SIZE])
{
	struct sdhci_msm_host *msm_host = sdhci_msm_host_from_crypto_profile(profile);

	return qcom_ice_generate_key(msm_host->ice, lt_key);
}