#include "dwcmshc_k230_sdhci_reset_shim.h"
static void dwcmshc_k230_sdhci_reset(struct sdhci_host *host, u8 mask)
{
	struct sdhci_pltfm_host *pltfm_host = sdhci_priv(host);
	struct dwcmshc_priv *dwc_priv = sdhci_pltfm_priv(pltfm_host);
	const struct k230_pltfm_data *k230_pdata = to_pltfm_data(dwc_priv, k230);
	u8 emmc_ctrl;

	dwcmshc_reset(host, mask);

	if (mask != SDHCI_RESET_ALL)
		return;

	emmc_ctrl = sdhci_readw(host, dwc_priv->vendor_specific_area1 + DWCMSHC_EMMC_CONTROL);
	sdhci_writeb(host, emmc_ctrl, dwc_priv->vendor_specific_area1 + DWCMSHC_EMMC_CONTROL);

	if (k230_pdata->is_emmc)
		dwcmshc_k230_phy_init(host);
	else
		sdhci_writel(host, 0x0, dwc_priv->vendor_specific_area1 + DWCMSHC_HOST_CTRL3);
}