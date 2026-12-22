#include "rzv2h_rspi_rx_type_shim.h"
static inline void rzv2h_rspi_rx_##type(struct rzv2h_rspi_priv *rspi,	\
					void *rxbuf,			\
					unsigned int index) {		\
	type buf = func(rspi->base + RSPI_SPDR);			\
	((type *)rxbuf)[index] = buf;					\
}