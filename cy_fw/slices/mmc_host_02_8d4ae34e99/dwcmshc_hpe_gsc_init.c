#include "dwcmshc_hpe_gsc_init_shim.h"
static int dwcmshc_hpe_gsc_init(struct device *dev, struct sdhci_host *host,
				struct dwcmshc_priv *dwc_priv)
{
	unsigned int reg_offset;
	struct regmap *soc_ctrl;
	int ret;

	/* Disable cmd conflict check and configure auto-tuning */
	dwcmshc_hpe_vendor_specific(host);

	/* Look up the GXP sysreg syscon and MSHCCS offset */
	soc_ctrl = syscon_regmap_lookup_by_phandle_args(dev->of_node,
							"hpe,gxp-sysreg",
							1, &reg_offset);
	if (IS_ERR(soc_ctrl)) {
		dev_err(dev, "failed to get hpe,gxp-sysreg syscon\n");
		return PTR_ERR(soc_ctrl);
	}

	/* Set SCGSyncDis (bit 18) to disable sync on HS200 RX delay lines */
	ret = regmap_update_bits(soc_ctrl, reg_offset,
				 HPE_GSC_MSHCCS_SCGSYNCDIS,
				 HPE_GSC_MSHCCS_SCGSYNCDIS);
	if (ret) {
		dev_err(dev, "failed to set SCGSyncDis in MSHCCS\n");
		return ret;
	}

	sdhci_enable_v4_mode(host);

	return 0;
}