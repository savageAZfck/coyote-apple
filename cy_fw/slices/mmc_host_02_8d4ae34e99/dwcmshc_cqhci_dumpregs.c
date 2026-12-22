#include "dwcmshc_cqhci_dumpregs_shim.h"
static void dwcmshc_cqhci_dumpregs(struct mmc_host *mmc)
{
	sdhci_dumpregs(mmc_priv(mmc));
}