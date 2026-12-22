#include "sdhci_msm_ice_import_key_shim.h"
static int sdhci_msm_ice_import_key(struct blk_crypto_profile *profile,
				    const u8 *raw_key, size_t raw_key_size,
				    u8 lt_key[BLK_CRYPTO_MAX_HW_WRAPPED_KEY_SIZE])
{
	struct sdhci_msm_host *msm_host = sdhci_msm_host_from_crypto_profile(profile);

	return qcom_ice_import_key(msm_host->ice, raw_key, raw_key_size, lt_key);
}