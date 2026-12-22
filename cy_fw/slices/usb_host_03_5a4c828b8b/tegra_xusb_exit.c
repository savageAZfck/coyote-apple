#include "tegra_xusb_exit_shim.h"
static void __exit tegra_xusb_exit(void)
{
	platform_driver_unregister(&tegra_xusb_driver);
}