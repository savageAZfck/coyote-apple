#include "qcom_spi_ecc_init_ctx_pipelined_shim.h"
static int qcom_spi_ecc_init_ctx_pipelined(struct nand_device *nand)
{
	struct qcom_nand_controller *snandc = nand_to_qcom_snand(nand);
	struct nand_ecc_props *reqs = &nand->ecc.requirements;
	struct nand_ecc_props *user = &nand->ecc.user_conf;
	struct nand_ecc_props *conf = &nand->ecc.ctx.conf;
	struct mtd_info *mtd = nanddev_to_mtd(nand);
	int cwperpage, bad_block_byte, ret;
	struct qpic_ecc *ecc_cfg;

	cwperpage = mtd->writesize / NANDC_STEP_SIZE;
	snandc->qspi->num_cw = cwperpage;

	ecc_cfg = kzalloc_obj(*ecc_cfg);
	if (!ecc_cfg)
		return -ENOMEM;

	if (user->step_size && user->strength) {
		ecc_cfg->step_size = user->step_size;
		ecc_cfg->strength = user->strength;
	} else if (reqs->step_size && reqs->strength) {
		ecc_cfg->step_size = reqs->step_size;
		ecc_cfg->strength = reqs->strength;
	} else {
		/* use defaults */
		ecc_cfg->step_size = NANDC_STEP_SIZE;
		ecc_cfg->strength = 4;
	}

	if (ecc_cfg->step_size != NANDC_STEP_SIZE) {
		dev_err(snandc->dev,
			"only %u bytes ECC step size is supported\n",
			NANDC_STEP_SIZE);
		ret = -EOPNOTSUPP;
		goto err_free_ecc_cfg;
	}

	switch (ecc_cfg->strength) {
	case 4:
		ecc_cfg->ecc_mode = ECC_MODE_4BIT;
		ecc_cfg->ecc_bytes_hw = 7;
		ecc_cfg->spare_bytes = 4;
		break;

	case 8:
		ecc_cfg->ecc_mode = ECC_MODE_8BIT;
		ecc_cfg->ecc_bytes_hw = 13;
		ecc_cfg->spare_bytes = 2;
		break;

	default:
		dev_err(snandc->dev,
			"only 4 or 8 bits ECC strength is supported\n");
		ret = -EOPNOTSUPP;
		goto err_free_ecc_cfg;
	}

	snandc->qspi->oob_buf = kmalloc(mtd->writesize + mtd->oobsize,
					GFP_KERNEL);
	if (!snandc->qspi->oob_buf) {
		ret = -ENOMEM;
		goto err_free_ecc_cfg;
	}

	memset(snandc->qspi->oob_buf, 0xff, mtd->writesize + mtd->oobsize);

	nand->ecc.ctx.priv = ecc_cfg;
	snandc->qspi->mtd = mtd;

	ecc_cfg->bbm_size = 1;
	ecc_cfg->bch_enabled = true;
	ecc_cfg->bytes = ecc_cfg->ecc_bytes_hw + ecc_cfg->spare_bytes + ecc_cfg->bbm_size;

	ecc_cfg->steps = cwperpage;
	ecc_cfg->cw_data = 516;
	ecc_cfg->cw_size = ecc_cfg->cw_data + ecc_cfg->bytes;
	bad_block_byte = mtd->writesize - ecc_cfg->cw_size * (cwperpage - 1) + 1;

	mtd_set_ooblayout(mtd, &qcom_spi_ooblayout);

	/*
	 * Free the temporary BAM transaction allocated initially by
	 * qcom_nandc_alloc(), and allocate a new one based on the
	 * updated max_cwperpage value.
	 */
	qcom_free_bam_transaction(snandc);

	snandc->max_cwperpage = cwperpage;

	snandc->bam_txn = qcom_alloc_bam_transaction(snandc);
	if (!snandc->bam_txn) {
		dev_err(snandc->dev, "failed to allocate BAM transaction\n");
		ret = -ENOMEM;
		goto err_free_ecc_cfg;
	}

	ecc_cfg->cfg0 = FIELD_PREP(CW_PER_PAGE_MASK, (cwperpage - 1)) |
			FIELD_PREP(UD_SIZE_BYTES_MASK, ecc_cfg->cw_data) |
			FIELD_PREP(DISABLE_STATUS_AFTER_WRITE, 1) |
			FIELD_PREP(NUM_ADDR_CYCLES_MASK, 3) |
			FIELD_PREP(ECC_PARITY_SIZE_BYTES_RS, ecc_cfg->ecc_bytes_hw) |
			FIELD_PREP(STATUS_BFR_READ, 0) |
			FIELD_PREP(SET_RD_MODE_AFTER_STATUS, 1) |
			FIELD_PREP(SPARE_SIZE_BYTES_MASK, ecc_cfg->spare_bytes);

	ecc_cfg->cfg1 = FIELD_PREP(NAND_RECOVERY_CYCLES_MASK, 0) |
			FIELD_PREP(CS_ACTIVE_BSY, 0) |
			FIELD_PREP(BAD_BLOCK_BYTE_NUM_MASK, bad_block_byte) |
			FIELD_PREP(BAD_BLOCK_IN_SPARE_AREA, 0) |
			FIELD_PREP(WR_RD_BSY_GAP_MASK, 20) |
			FIELD_PREP(WIDE_FLASH, 0) |
			FIELD_PREP(ENABLE_BCH_ECC, ecc_cfg->bch_enabled);

	ecc_cfg->cfg0_raw = FIELD_PREP(CW_PER_PAGE_MASK, (cwperpage - 1)) |
			    FIELD_PREP(NUM_ADDR_CYCLES_MASK, 3) |
			    FIELD_PREP(UD_SIZE_BYTES_MASK, ecc_cfg->cw_size) |
			    FIELD_PREP(SPARE_SIZE_BYTES_MASK, 0);

	ecc_cfg->cfg1_raw = FIELD_PREP(NAND_RECOVERY_CYCLES_MASK, 0) |
			    FIELD_PREP(CS_ACTIVE_BSY, 0) |
			    FIELD_PREP(BAD_BLOCK_BYTE_NUM_MASK, 17) |
			    FIELD_PREP(BAD_BLOCK_IN_SPARE_AREA, 1) |
			    FIELD_PREP(WR_RD_BSY_GAP_MASK, 20) |
			    FIELD_PREP(WIDE_FLASH, 0) |
			    FIELD_PREP(DEV0_CFG1_ECC_DISABLE, 1);

	ecc_cfg->ecc_bch_cfg = FIELD_PREP(ECC_CFG_ECC_DISABLE, !ecc_cfg->bch_enabled) |
			       FIELD_PREP(ECC_SW_RESET, 0) |
			       FIELD_PREP(ECC_NUM_DATA_BYTES_MASK, ecc_cfg->cw_data) |
			       FIELD_PREP(ECC_FORCE_CLK_OPEN, 1) |
			       FIELD_PREP(ECC_MODE_MASK, ecc_cfg->ecc_mode) |
			       FIELD_PREP(ECC_PARITY_SIZE_BYTES_BCH_MASK, ecc_cfg->ecc_bytes_hw);

	ecc_cfg->ecc_buf_cfg = FIELD_PREP(NUM_STEPS_MASK, 0x203);

	conf->step_size = ecc_cfg->step_size;
	conf->strength = ecc_cfg->strength;

	snandc->regs->clrflashstatus = cpu_to_le32(FS_READY_BSY_N);
	snandc->regs->clrreadstatus = cpu_to_le32(0xc0);
	snandc->regs->erased_cw_detect_cfg_clr = cpu_to_le32(CLR_ERASED_PAGE_DET);
	snandc->regs->erased_cw_detect_cfg_set = cpu_to_le32(SET_ERASED_PAGE_DET);

	dev_dbg(snandc->dev, "ECC strength: %u bits per %u bytes\n",
		ecc_cfg->strength, ecc_cfg->step_size);

	return 0;

err_free_ecc_cfg:
	kfree(ecc_cfg);
	return ret;
}