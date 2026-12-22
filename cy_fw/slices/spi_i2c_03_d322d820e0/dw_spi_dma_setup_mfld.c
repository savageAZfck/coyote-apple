#include "dw_spi_dma_setup_mfld_shim.h"
void dw_spi_dma_setup_mfld(struct dw_spi *dws)
{
	dws->dma_ops = &dw_spi_dma_mfld_ops;
}