#include "dw_spi_dma_setup_generic_shim.h"
void dw_spi_dma_setup_generic(struct dw_spi *dws)
{
	dws->dma_ops = &dw_spi_dma_generic_ops;
}