#include "ffa_init_shim.h"
static int __init ffa_init(void)
{
	int ret;

	ffa_pdev = platform_device_register_simple(FFA_PLATFORM_NAME,
						   PLATFORM_DEVID_NONE,
						   NULL, 0);
	if (IS_ERR(ffa_pdev))
		return PTR_ERR(ffa_pdev);

	ret = platform_driver_register(&ffa_driver);
	if (ret)
		platform_device_unregister(ffa_pdev);

	return ret;
}