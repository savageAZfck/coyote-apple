#include "sdhci_msm_ice_prepare_key_shim.h"
static int sdhci_msm_ice_prepare_key(struct blk_crypto_profile *profile,
				     const u8 *lt_key, size_t lt_key_size,
				     u8 eph_key[BLK_CRYPTO_MAX_HW_WRAPPED_KEY_SIZE])
{
	struct sdhci_msm_host *msm_host = sdhci_msm_host_from_crypto_profile(profile);

	return qcom_ice_prepare_key(msm_host->ice, lt_key, lt_key_size, eph_key);
}