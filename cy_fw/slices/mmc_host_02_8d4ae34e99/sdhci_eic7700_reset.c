#include "sdhci_eic7700_reset_shim.h"
static void sdhci_eic7700_reset(struct sdhci_host *host, u8 mask)
{
	sdhci_reset(host, mask);

	/* after reset all, the phy's config will be clear */
	if (mask == SDHCI_RESET_ALL)
		sdhci_eic7700_config_phy(host);
}