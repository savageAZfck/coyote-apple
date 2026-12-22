#include "msm_config_vqmmc_regulator_shim.h"
static void msm_config_vqmmc_regulator(struct mmc_host *mmc, bool hpm)
{
	int load;

	if (!hpm)
		load = 0;
	else if (!mmc->card)
		load = max(MMC_VQMMC_MAX_LOAD_UA, SD_VQMMC_MAX_LOAD_UA);
	else if (mmc_card_sd(mmc->card))
		load = SD_VQMMC_MAX_LOAD_UA;
	else
		return;

	regulator_set_load(mmc->supply.vqmmc, load);
}