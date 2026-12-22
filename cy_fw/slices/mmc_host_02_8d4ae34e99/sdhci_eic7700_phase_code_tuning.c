#include "sdhci_eic7700_phase_code_tuning_shim.h"
static int sdhci_eic7700_phase_code_tuning(struct sdhci_host *host, u32 opcode)
{
	struct sdhci_pltfm_host *pltfm_host = sdhci_priv(host);
	struct dwcmshc_priv *priv = sdhci_pltfm_priv(pltfm_host);
	u32 sd_caps = MMC_CAP2_NO_MMC | MMC_CAP2_NO_SDIO;
	int phase_code = -1;
	int code_range = -1;
	bool is_sd = false;
	int code_min = -1;
	int code_max = -1;
	int cmd_error = 0;
	int ret = 0;
	int i = 0;

	if ((host->mmc->caps2 & sd_caps) == sd_caps)
		is_sd = true;

	for (i = 0; i <= MAX_PHASE_CODE; i++) {
		/* Centered Phase code */
		sdhci_writew(host, i, priv->vendor_specific_area1 + DWCMSHC_AT_STAT);
		ret = mmc_send_tuning(host->mmc, opcode, &cmd_error);
		host->ops->reset(host, SDHCI_RESET_CMD | SDHCI_RESET_DATA);

		if (ret) {
			/* SD specific range tracking */
			if (is_sd && code_min != -1 && code_max != -1) {
				if (code_max - code_min > code_range) {
					code_range = code_max - code_min;
					phase_code = (code_min + code_max) / 2;
					if (code_range > TUNING_RANGE_THRESHOLD)
						break;
				}
				code_min = -1;
				code_max = -1;
			}
			/* EMMC breaks after first valid range */
			if (!is_sd && code_min != -1 && code_max != -1)
				break;
		} else {
			/* Track valid phase code range */
			if (code_min == -1) {
				code_min = i;
				if (!is_sd)
					continue;
			}
			code_max = i;
			if (is_sd && i == MAX_PHASE_CODE) {
				if (code_max - code_min > code_range) {
					code_range = code_max - code_min;
					phase_code = (code_min + code_max) / 2;
				}
			}
		}
	}

	/* Handle tuning failure case */
	if ((is_sd && phase_code == -1) ||
	    (!is_sd && code_min == -1 && code_max == -1)) {
		pr_err("%s: phase code tuning failed!\n", mmc_hostname(host->mmc));
		sdhci_writew(host, 0, priv->vendor_specific_area1 + DWCMSHC_AT_STAT);
		return -EIO;
	}
	if (!is_sd)
		phase_code = (code_min + code_max) / 2;

	sdhci_writew(host, phase_code, priv->vendor_specific_area1 + DWCMSHC_AT_STAT);

	/* SD specific final verification */
	if (is_sd) {
		ret = mmc_send_tuning(host->mmc, opcode, &cmd_error);
		host->ops->reset(host, SDHCI_RESET_CMD | SDHCI_RESET_DATA);
		if (ret) {
			pr_err("%s: Final phase code 0x%x verification failed!\n",
			       mmc_hostname(host->mmc), phase_code);
			return ret;
		}
	}

	return 0;
}