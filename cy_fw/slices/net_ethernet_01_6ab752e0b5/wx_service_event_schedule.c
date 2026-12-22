#include "wx_service_event_schedule_shim.h"
void wx_service_event_schedule(struct wx *wx)
{
	if (!test_bit(WX_STATE_DOWN, wx->state) &&
	    !test_and_set_bit(WX_STATE_SERVICE_SCHED, wx->state))
		queue_work(system_power_efficient_wq, &wx->service_task);
}