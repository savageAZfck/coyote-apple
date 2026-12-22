#include "wx_service_event_complete_shim.h"
void wx_service_event_complete(struct wx *wx)
{
	if (WARN_ON(!test_bit(WX_STATE_SERVICE_SCHED, wx->state)))
		return;

	/* flush memory to make sure state is correct before next watchdog */
	smp_mb__before_atomic();
	clear_bit(WX_STATE_SERVICE_SCHED, wx->state);
}