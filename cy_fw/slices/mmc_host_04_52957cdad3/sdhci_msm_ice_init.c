#include "sdhci_msm_ice_init_shim.h"
static int sdhci_msm_ice_init(struct sdhci_msm_host *msm_host,
			      struct cqhci_host *cq_host)
{
	struct mmc_host *mmc = msm_host->mmc;
	struct blk_crypto_profile *profile = &mmc->crypto_profile;
	struct device *dev = mmc_dev(mmc);
	struct qcom_ice *ice;
	union cqhci_crypto_capabilities caps;
	union cqhci_crypto_cap_entry cap;
	int err;
	int i;

	if (!(cqhci_readl(cq_host, CQHCI_CAP) & CQHCI_CAP_CS))
		return 0;

	ice = devm_of_qcom_ice_get(dev);
	if (ice == ERR_PTR(-EOPNOTSUPP)) {
		dev_warn(dev, "Disabling inline encryption support\n");
		ice = NULL;
	}

	if (IS_ERR_OR_NULL(ice))
		return PTR_ERR_OR_ZERO(ice);

	if (qcom_ice_get_supported_key_type(ice) != BLK_CRYPTO_KEY_TYPE_RAW) {
		dev_warn(dev, "Wrapped keys not supported. Disabling inline encryption support.\n");
		return 0;
	}

	msm_host->ice = ice;

	/* Initialize the blk_crypto_profile */

	caps.reg_val = cpu_to_le32(cqhci_readl(cq_host, CQHCI_CCAP));

	/* The number of keyslots supported is (CFGC+1) */
	err = devm_blk_crypto_profile_init(dev, profile, caps.config_count + 1);
	if (err)
		return err;

	profile->ll_ops = sdhci_msm_crypto_ops;
	profile->max_dun_bytes_supported = 4;
	profile->key_types_supported = qcom_ice_get_supported_key_type(ice);
	profile->dev = dev;

	/*
	 * Currently this driver only supports AES-256-XTS.  All known versions
	 * of ICE support it, but to be safe make sure it is really declared in
	 * the crypto capability registers.  The crypto capability registers
	 * also give the supported data unit size(s).
	 */
	for (i = 0; i < caps.num_crypto_cap; i++) {
		cap.reg_val = cpu_to_le32(cqhci_readl(cq_host,
						      CQHCI_CRYPTOCAP +
						      i * sizeof(__le32)));
		if (cap.algorithm_id == CQHCI_CRYPTO_ALG_AES_XTS &&
		    cap.key_size == CQHCI_CRYPTO_KEY_SIZE_256)
			profile->modes_supported[BLK_ENCRYPTION_MODE_AES_256_XTS] |=
				cap.sdus_mask * 512;
	}

	mmc->caps2 |= MMC_CAP2_CRYPTO;
	return 0;
}