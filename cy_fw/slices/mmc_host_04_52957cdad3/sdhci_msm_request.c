#include "sdhci_msm_request_shim.h"
static void sdhci_msm_request(struct mmc_host *mmc, struct mmc_request *mrq)
{
	struct sdhci_host *host = mmc_priv(mmc);

	/* Only need to handle non-CQE crypto requests in this path */
	if (mmc->caps2 & MMC_CAP2_CRYPTO)
		sdhci_msm_ice_cfg(host, mrq);

	sdhci_request(mmc, mrq);
}