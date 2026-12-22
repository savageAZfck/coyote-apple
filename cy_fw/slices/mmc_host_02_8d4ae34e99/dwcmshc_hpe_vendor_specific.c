#include "dwcmshc_hpe_vendor_specific_shim.h"
static void dwcmshc_hpe_vendor_specific(struct sdhci_host *host)
{
	struct sdhci_pltfm_host *pltfm_host = sdhci_priv(host);
	struct dwcmshc_priv *dwc_priv = sdhci_pltfm_priv(pltfm_host);
	u32 atctrl;
	u8 extra;

	extra = sdhci_readb(host, dwc_priv->vendor_specific_area1 + DWCMSHC_HOST_CTRL3);
	extra &= ~DWCMSHC_HOST_CTRL3_CMD_CONFLICT;
	sdhci_writeb(host, extra, dwc_priv->vendor_specific_area1 + DWCMSHC_HOST_CTRL3);

	atctrl = AT_CTRL_AT_EN | AT_CTRL_SWIN_TH_EN | AT_CTRL_TUNE_CLK_STOP_EN |
		FIELD_PREP(AT_CTRL_PRE_CHANGE_DLY_MASK, 3) |
		FIELD_PREP(AT_CTRL_POST_CHANGE_DLY_MASK, AT_CTRL_POST_CHANGE_DLY) |
		FIELD_PREP(AT_CTRL_SWIN_TH_VAL_MASK, 2);
	sdhci_writel(host, atctrl, dwc_priv->vendor_specific_area1 + DWCMSHC_EMMC_ATCTRL);
}