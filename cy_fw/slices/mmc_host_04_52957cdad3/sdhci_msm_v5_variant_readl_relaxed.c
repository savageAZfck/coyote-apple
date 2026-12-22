#include "sdhci_msm_v5_variant_readl_relaxed_shim.h"
static u32 sdhci_msm_v5_variant_readl_relaxed(struct sdhci_host *host,
		u32 offset)
{
	return readl_relaxed(host->ioaddr + offset);
}