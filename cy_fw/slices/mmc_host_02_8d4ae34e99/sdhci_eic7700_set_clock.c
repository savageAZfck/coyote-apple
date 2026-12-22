#include "sdhci_eic7700_set_clock_shim.h"
static void sdhci_eic7700_set_clock(struct sdhci_host *host, unsigned int clock)
{
	struct sdhci_pltfm_host *pltfm_host = sdhci_priv(host);
	u16 clk;

	host->mmc->actual_clock = clock;

	if (clock == 0) {
		sdhci_set_clock(host, clock);
		return;
	}

	clk_set_rate(pltfm_host->clk, clock);

	clk = sdhci_readw(host, SDHCI_CLOCK_CONTROL);
	clk |= SDHCI_CLOCK_INT_EN;
	sdhci_writew(host, clk, SDHCI_CLOCK_CONTROL);

	dwcmshc_enable_card_clk(host);
}