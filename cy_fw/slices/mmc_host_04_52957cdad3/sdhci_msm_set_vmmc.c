#include "sdhci_msm_set_vmmc_shim.h"
static int sdhci_msm_set_vmmc(struct sdhci_msm_host *msm_host,
			      struct mmc_host *mmc, bool hpm)
{
	if (IS_ERR(mmc->supply.vmmc))
		return 0;

	msm_config_vmmc_regulator(mmc, hpm);

	return mmc_regulator_set_ocr(mmc, mmc->supply.vmmc, mmc->ios.vdd);
}