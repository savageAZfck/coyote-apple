#include "acpm_clk_pdev_unregister_shim.h"
static void acpm_clk_pdev_unregister(void *data)
{
	platform_device_unregister(data);
}