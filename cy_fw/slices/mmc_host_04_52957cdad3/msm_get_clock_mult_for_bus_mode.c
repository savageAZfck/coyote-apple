#include "msm_get_clock_mult_for_bus_mode_shim.h"
static unsigned int msm_get_clock_mult_for_bus_mode(struct sdhci_host *host,
						    unsigned int clock,
						    unsigned int timing)
{
	/*
	 * The SDHC requires internal clock frequency to be double the
	 * actual clock that will be set for DDR mode. The controller
	 * uses the faster clock(100/400MHz) for some of its parts and
	 * send the actual required clock (50/200MHz) to the card.
	 */
	if (timing == MMC_TIMING_UHS_DDR50 ||
	    timing == MMC_TIMING_MMC_DDR52 ||
	    (timing == MMC_TIMING_MMC_HS400 &&
	    clock == MMC_HS200_MAX_DTR) ||
	    host->flags & SDHCI_HS400_TUNING)
		return 2;
	return 1;
}