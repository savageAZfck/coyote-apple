#include "sdhci_msm_ice_resume_shim.h"
static int sdhci_msm_ice_resume(struct sdhci_msm_host *msm_host)
{
	if (msm_host->mmc->caps2 & MMC_CAP2_CRYPTO)
		return qcom_ice_resume(msm_host->ice);

	return 0;
}