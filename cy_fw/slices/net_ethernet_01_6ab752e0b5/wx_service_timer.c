#include "wx_service_timer_shim.h"
void wx_service_timer(struct timer_list *t)
{
	struct wx *wx = timer_container_of(wx, t, service_timer);
	unsigned long next_event_offset = HZ * 2;

	/* Reset the timer */
	mod_timer(&wx->service_timer, next_event_offset + jiffies);

	wx_service_event_schedule(wx);
}