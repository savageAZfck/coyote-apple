#include "ehci_brcm_exit_shim.h"
static void __exit ehci_brcm_exit(void)
{
	platform_driver_unregister(&ehci_brcm_driver);
}