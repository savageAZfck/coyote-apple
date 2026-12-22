#include "sdhci_msm_ice_cfg_shim.h"
static void sdhci_msm_ice_cfg(struct sdhci_host *host, struct mmc_request *mrq)
{
	struct sdhci_pltfm_host *pltfm_host = sdhci_priv(host);
	struct sdhci_msm_host *msm_host = sdhci_pltfm_priv(pltfm_host);
	struct mmc_host *mmc = msm_host->mmc;
	struct cqhci_host *cq_host = mmc->cqe_private;
	unsigned int crypto_params = 0;
	int key_index;

	if (mrq->crypto_ctx) {
		if (!msm_host->non_cqe_ice_init_done) {
			sdhci_msm_non_cqe_ice_init(host);
			msm_host->non_cqe_ice_init_done = true;
		}

		key_index = mrq->crypto_key_slot;
		crypto_params = FIELD_PREP(ICE_HCI_PARAM_CE, 1) |
				FIELD_PREP(ICE_HCI_PARAM_CCI, key_index);

		cqhci_writel(cq_host, crypto_params, NONCQ_CRYPTO_PARM);
		cqhci_writel(cq_host, lower_32_bits(mrq->crypto_ctx->bc_dun[0]),
			     NONCQ_CRYPTO_DUN);
	} else {
		cqhci_writel(cq_host, crypto_params, NONCQ_CRYPTO_PARM);
	}

	/* Ensure crypto configuration is written before proceeding */
	wmb();
}