#include "sdhci_msm_ice_derive_sw_secret_shim.h"
static int sdhci_msm_ice_derive_sw_secret(struct blk_crypto_profile *profile,
					  const u8 *eph_key, size_t eph_key_size,
					  u8 sw_secret[BLK_CRYPTO_SW_SECRET_SIZE])
{
	struct sdhci_msm_host *msm_host = sdhci_msm_host_from_crypto_profile(profile);

	return qcom_ice_derive_sw_secret(msm_host->ice, eph_key, eph_key_size,
					 sw_secret);
}