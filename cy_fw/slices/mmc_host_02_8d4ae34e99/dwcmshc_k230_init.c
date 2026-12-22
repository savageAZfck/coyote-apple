#include "dwcmshc_k230_init_shim.h"
static int dwcmshc_k230_init(struct device *dev, struct sdhci_host *host,
			     struct dwcmshc_priv *dwc_priv)
{
	const struct k230_pltfm_data *k230_pdata = to_pltfm_data(dwc_priv, k230);
	static const char * const clk_ids[] = {"block", "timer", "axi"};
	struct device_node *usb_phy_node;
	struct k230_priv *k230_priv;
	u32 data;
	int ret;

	k230_priv = devm_kzalloc(dev, sizeof(struct k230_priv), GFP_KERNEL);
	if (!k230_priv)
		return -ENOMEM;

	dwc_priv->priv = k230_priv;

	usb_phy_node = of_parse_phandle(dev->of_node, "canaan,usb-phy", 0);
	if (!usb_phy_node)
		return dev_err_probe(dev, -ENODEV, "Failed to find canaan,usb-phy phandle\n");

	k230_priv->hi_sys_regmap = device_node_to_regmap(usb_phy_node);
	of_node_put(usb_phy_node);

	if (IS_ERR(k230_priv->hi_sys_regmap))
		return dev_err_probe(dev, PTR_ERR(k230_priv->hi_sys_regmap),
				     "Failed to get k230-usb-phy regmap\n");

	ret = dwcmshc_get_enable_other_clks(mmc_dev(host->mmc), dwc_priv,
					    ARRAY_SIZE(clk_ids), clk_ids);
	if (ret)
		return dev_err_probe(dev, ret, "Failed to get/enable k230 mmc other clocks\n");

	if (k230_pdata->is_emmc) {
		host->flags &= ~SDHCI_SIGNALING_330;
		dwc_priv->flags |= FLAG_IO_FIXED_1V8;
	} else {
		host->mmc->caps |= MMC_CAP_SD_HIGHSPEED;
		host->quirks2 |= SDHCI_QUIRK2_NO_1_8_V;
	}

	ret = regmap_read(k230_priv->hi_sys_regmap, k230_pdata->ctrl_reg, &data);
	if (ret)
		return dev_err_probe(dev, ret, "Failed to read control reg 0x%x\n",
				     k230_pdata->ctrl_reg);

	data |= k230_pdata->write_prot_bit | k230_pdata->vol_stable_bit;
	ret = regmap_write(k230_priv->hi_sys_regmap, k230_pdata->ctrl_reg, data);
	if (ret)
		return dev_err_probe(dev, ret, "Failed to write control reg 0x%x\n",
				     k230_pdata->ctrl_reg);

	return 0;
}