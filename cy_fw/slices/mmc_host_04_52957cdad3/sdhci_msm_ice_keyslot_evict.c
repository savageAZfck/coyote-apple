#include "sdhci_msm_ice_keyslot_evict_shim.h"
static int sdhci_msm_ice_keyslot_evict(struct blk_crypto_profile *profile,
				       const struct blk_crypto_key *key,
				       unsigned int slot)
{
	struct sdhci_msm_host *msm_host =
		sdhci_msm_host_from_crypto_profile(profile);

	return qcom_ice_evict_key(msm_host->ice, slot);
}