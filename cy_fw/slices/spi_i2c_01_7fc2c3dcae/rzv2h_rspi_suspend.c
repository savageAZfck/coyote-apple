#include "rzv2h_rspi_suspend_shim.h"
static int rzv2h_rspi_suspend(struct device *dev)
{
	struct rzv2h_rspi_priv *rspi = dev_get_drvdata(dev);

	return spi_controller_suspend(rspi->controller);
}