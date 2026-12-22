#include "qcom_spi_config_cw_read_shim.h"
static void
qcom_spi_config_cw_read(struct qcom_nand_controller *snandc, bool use_ecc, int cw)
{
	__le32 *reg = &snandc->regs->read_location0;
	int num_cw = snandc->qspi->num_cw;

	qcom_write_reg_dma(snandc, reg, NAND_READ_LOCATION_0, 4, NAND_BAM_NEXT_SGL);
	if (cw == (num_cw - 1)) {
		reg = &snandc->regs->read_location_last0;
		qcom_write_reg_dma(snandc, reg, NAND_READ_LOCATION_LAST_CW_0, 4,
				   NAND_BAM_NEXT_SGL);
	}

	qcom_write_reg_dma(snandc, &snandc->regs->cmd, NAND_FLASH_CMD, 1, NAND_BAM_NEXT_SGL);
	qcom_write_reg_dma(snandc, &snandc->regs->exec, NAND_EXEC_CMD, 1, NAND_BAM_NEXT_SGL);

	if (use_ecc) {
		qcom_read_reg_dma(snandc, NAND_FLASH_STATUS, 2, 0);
		qcom_read_reg_dma(snandc, NAND_ERASED_CW_DETECT_STATUS, 1,
				  NAND_BAM_NEXT_SGL);
	} else {
		qcom_read_reg_dma(snandc, NAND_FLASH_STATUS, 1,
				  NAND_BAM_NEXT_SGL);
	}
}