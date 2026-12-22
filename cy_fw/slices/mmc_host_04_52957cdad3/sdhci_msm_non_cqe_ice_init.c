#include "sdhci_msm_non_cqe_ice_init_shim.h"
static void sdhci_msm_non_cqe_ice_init(struct sdhci_host *host)
{
	struct sdhci_pltfm_host *pltfm_host = sdhci_priv(host);
	struct sdhci_msm_host *msm_host = sdhci_pltfm_priv(pltfm_host);
	struct mmc_host *mmc = msm_host->mmc;
	struct cqhci_host *cq_host = mmc->cqe_private;
	u32 config;

	config = sdhci_readl(host, HC_VENDOR_SPECIFIC_FUNC4);
	config &= ~DISABLE_CRYPTO;
	sdhci_writel(host, config, HC_VENDOR_SPECIFIC_FUNC4);
	config = cqhci_readl(cq_host, CQHCI_CFG);
	config |= CRYPTO_GENERAL_ENABLE;
	cqhci_writel(cq_host, config, CQHCI_CFG);
}