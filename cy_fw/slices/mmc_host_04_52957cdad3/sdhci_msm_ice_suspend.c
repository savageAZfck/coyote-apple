#include "sdhci_msm_ice_suspend_shim.h"
static int sdhci_msm_ice_suspend(struct sdhci_msm_host *msm_host)
{
	if (msm_host->mmc->caps2 & MMC_CAP2_CRYPTO)
		return qcom_ice_suspend(msm_host->ice);

	return 0;
}