#include "qcom_spi_ooblayout_ecc_shim.h"
static int qcom_spi_ooblayout_ecc(struct mtd_info *mtd, int section,
				  struct mtd_oob_region *oobregion)
{
	struct nand_device *nand = mtd_to_nanddev(mtd);
	struct qcom_nand_controller *snandc = nand_to_qcom_snand(nand);
	struct qpic_ecc *qecc = snandc->qspi->ecc;

	switch (section) {
	case 0:
		oobregion->offset = 0;
		oobregion->length = qecc->bytes * (qecc->steps - 1) +
				    qecc->bbm_size;
		return 0;
	case 1:
		oobregion->offset = qecc->bytes * (qecc->steps - 1) +
				    qecc->bbm_size +
				    qecc->steps * 4;
		oobregion->length = mtd->oobsize - oobregion->offset;
		return 0;
	}

	return -ERANGE;
}