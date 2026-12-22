#include "sdhci_eic7700_set_uhs_wrapper_shim.h"
static void sdhci_eic7700_set_uhs_wrapper(struct sdhci_host *host, unsigned int timing)
{
	u32 sd_caps = MMC_CAP2_NO_MMC | MMC_CAP2_NO_SDIO;

	if ((host->mmc->caps2 & sd_caps) == sd_caps)
		sdhci_set_uhs_signaling(host, timing);
	else
		sdhci_eic7700_set_uhs_signaling(host, timing);
}