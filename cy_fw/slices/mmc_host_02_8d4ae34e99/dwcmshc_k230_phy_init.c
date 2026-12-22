#include "dwcmshc_k230_phy_init_shim.h"
static int dwcmshc_k230_phy_init(struct sdhci_host *host)
{
	struct sdhci_pltfm_host *pltfm_host = sdhci_priv(host);
	struct dwcmshc_priv *dwc_priv = sdhci_pltfm_priv(pltfm_host);
	u32 rxsel;
	u32 val;
	u32 reg;
	int ret;

	/* reset phy */
	sdhci_writew(host, 0, PHY_CNFG_R);

	/* Disable the clock */
	sdhci_writew(host, 0, SDHCI_CLOCK_CONTROL);

	rxsel = dwc_priv->flags & FLAG_IO_FIXED_1V8 ? PHY_PAD_RXSEL_1V8 : PHY_PAD_RXSEL_3V3;

	val = rxsel;
	val |= FIELD_PREP(PHY_PAD_TXSLEW_CTRL_P_MASK, PHY_PAD_TXSLEW_CTRL_P_k230);
	val |= FIELD_PREP(PHY_PAD_TXSLEW_CTRL_N_MASK, PHY_PAD_TXSLEW_CTRL_N_k230);
	val |= FIELD_PREP(PHY_PAD_WEAKPULL_MASK, PHY_PAD_WEAKPULL_PULLUP);

	sdhci_writew(host, val, PHY_CMDPAD_CNFG_R);
	sdhci_writew(host, val, PHY_DATAPAD_CNFG_R);
	sdhci_writew(host, val, PHY_RSTNPAD_CNFG_R);

	val = rxsel;
	val |= FIELD_PREP(PHY_PAD_TXSLEW_CTRL_P_MASK, PHY_PAD_TXSLEW_CTRL_P_k230);
	val |= FIELD_PREP(PHY_PAD_TXSLEW_CTRL_N_MASK, PHY_PAD_TXSLEW_CTRL_N_k230);
	sdhci_writew(host, val, PHY_CLKPAD_CNFG_R);

	val = rxsel;
	val |= FIELD_PREP(PHY_PAD_WEAKPULL_MASK, PHY_PAD_WEAKPULL_PULLDOWN);
	val |= FIELD_PREP(PHY_PAD_TXSLEW_CTRL_P_MASK, PHY_PAD_TXSLEW_CTRL_P_k230);
	val |= FIELD_PREP(PHY_PAD_TXSLEW_CTRL_N_MASK, PHY_PAD_TXSLEW_CTRL_N_k230);
	sdhci_writew(host, val, PHY_STBPAD_CNFG_R);

	sdhci_k230_config_phy_delay(host);

	/* Wait max 150 ms */
	ret = read_poll_timeout(sdhci_readl, reg,
				(reg & FIELD_PREP(PHY_CNFG_PHY_PWRGOOD_MASK, 1)),
				10, 150000, false, host, PHY_CNFG_R);
	if (ret) {
		dev_err(mmc_dev(host->mmc), "READ PHY PWRGOOD timeout!\n");
		return -ETIMEDOUT;
	}

	reg = FIELD_PREP(PHY_CNFG_PAD_SN_MASK, PHY_CNFG_PAD_SN_k230) |
	      FIELD_PREP(PHY_CNFG_PAD_SP_MASK, PHY_CNFG_PAD_SP_k230);
	sdhci_writel(host, reg, PHY_CNFG_R);

	/* de-assert the phy */
	reg |= PHY_CNFG_RSTN_DEASSERT;
	sdhci_writel(host, reg, PHY_CNFG_R);

	return 0;
}