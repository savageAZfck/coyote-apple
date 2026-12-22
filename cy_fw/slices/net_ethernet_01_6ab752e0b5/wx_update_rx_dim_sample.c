#include "wx_update_rx_dim_sample_shim.h"
static void wx_update_rx_dim_sample(struct wx_q_vector *q_vector)
{
	struct dim_sample sample = {};

	dim_update_sample(q_vector->total_events,
			  q_vector->rx.total_packets,
			  q_vector->rx.total_bytes,
			  &sample);

	net_dim(&q_vector->rx.dim, &sample);
}