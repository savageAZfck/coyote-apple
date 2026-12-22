#include "rzv2h_rspi_resume_shim.h"
static int rzv2h_rspi_resume(struct device *dev)
{
	struct rzv2h_rspi_priv *rspi = dev_get_drvdata(dev);

	return spi_controller_resume(rspi->controller);
}