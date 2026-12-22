#include "sdhci_msm_ice_enable_shim.h"
static void sdhci_msm_ice_enable(struct sdhci_msm_host *msm_host)
{
	if (msm_host->mmc->caps2 & MMC_CAP2_CRYPTO)
		qcom_ice_enable(msm_host->ice);
}