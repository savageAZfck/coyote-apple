#include "ffa_exit_shim.h"
static void __exit ffa_exit(void)
{
	platform_device_unregister(ffa_pdev);
	platform_driver_unregister(&ffa_driver);
}