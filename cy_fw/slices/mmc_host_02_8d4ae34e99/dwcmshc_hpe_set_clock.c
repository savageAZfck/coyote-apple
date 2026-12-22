#include "dwcmshc_hpe_set_clock_shim.h"
static void dwcmshc_hpe_set_clock(struct sdhci_host *host, unsigned int clock)
{
	u16 clk;

	host->mmc->actual_clock = 0;

	sdhci_writew(host, 0, SDHCI_CLOCK_CONTROL);

	if (clock == 0)
		return;

	clk = sdhci_calc_clk(host, clock, &host->mmc->actual_clock);

	if (host->mmc->actual_clock == 200000000)
		clk |= (1 << SDHCI_DIVIDER_SHIFT);

	sdhci_enable_clk(host, clk);
}