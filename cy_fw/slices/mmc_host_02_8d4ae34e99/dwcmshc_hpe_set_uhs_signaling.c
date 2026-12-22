#include "dwcmshc_hpe_set_uhs_signaling_shim.h"
static void dwcmshc_hpe_set_uhs_signaling(struct sdhci_host *host, unsigned int timing)
{
	dwcmshc_set_uhs_signaling(host, timing);
	dwcmshc_hpe_set_emmc(host);
}