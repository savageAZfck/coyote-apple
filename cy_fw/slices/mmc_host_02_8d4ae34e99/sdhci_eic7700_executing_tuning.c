#include "sdhci_eic7700_executing_tuning_shim.h"
static int sdhci_eic7700_executing_tuning(struct sdhci_host *host, u32 opcode)
{
	struct sdhci_pltfm_host *pltfm_host = sdhci_priv(host);
	struct dwcmshc_priv *priv = sdhci_pltfm_priv(pltfm_host);
	u32 emmc_caps = MMC_CAP2_NO_SD | MMC_CAP2_NO_SDIO;
	int ret = 0;
	u16 ctrl;
	u32 val;

	ctrl = sdhci_readw(host, SDHCI_HOST_CONTROL2);
	ctrl &= ~SDHCI_CTRL_TUNED_CLK;
	sdhci_writew(host, ctrl, SDHCI_HOST_CONTROL2);

	val = sdhci_readl(host, priv->vendor_specific_area1 + DWCMSHC_EMMC_ATCTRL);
	val |= AT_CTRL_SW_TUNE_EN;
	sdhci_writew(host, val, priv->vendor_specific_area1 + DWCMSHC_EMMC_ATCTRL);

	sdhci_writew(host, 0, priv->vendor_specific_area1 + DWCMSHC_AT_STAT);
	sdhci_writew(host, 0x0, SDHCI_CMD_DATA);

	if ((host->mmc->caps2 & emmc_caps) == emmc_caps) {
		ret = sdhci_eic7700_delay_tuning(host, opcode);
		if (ret)
			return ret;
	}

	ret = sdhci_eic7700_phase_code_tuning(host, opcode);
	if (ret)
		return ret;

	return 0;
}