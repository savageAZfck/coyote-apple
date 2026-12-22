#include "dwcmshc_k230_sdhci_set_clock_shim.h"
static void dwcmshc_k230_sdhci_set_clock(struct sdhci_host *host, unsigned int clock)
{
	u16 clk;

	sdhci_set_clock(host, clock);

	clk = sdhci_readw(host, SDHCI_CLOCK_CONTROL);
	/*
	 * It is necessary to enable SDHCI_PROG_CLOCK_MODE. This is a
	 * vendor-specific quirk. If this is not done, the eMMC will be
	 * unable to read or write.
	 */
	clk |= SDHCI_PROG_CLOCK_MODE;
	sdhci_writew(host, clk, SDHCI_CLOCK_CONTROL);
}