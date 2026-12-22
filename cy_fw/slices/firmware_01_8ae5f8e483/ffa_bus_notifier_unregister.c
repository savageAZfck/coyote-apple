#include "ffa_bus_notifier_unregister_shim.h"
static void ffa_bus_notifier_unregister(void)
{
	if (!drv_info->bus_notifier_registered)
		return;

	bus_unregister_notifier(&ffa_bus_type, &ffa_bus_nb);
	drv_info->bus_notifier_registered = false;
}