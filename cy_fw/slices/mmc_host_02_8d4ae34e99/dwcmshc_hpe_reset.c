#include "dwcmshc_hpe_reset_shim.h"
static void dwcmshc_hpe_reset(struct sdhci_host *host, u8 mask)
{
	dwcmshc_reset(host, mask);
	dwcmshc_hpe_vendor_specific(host);
	dwcmshc_hpe_set_emmc(host);
}