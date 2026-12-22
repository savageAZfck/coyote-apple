#include "wx_update_tx_dim_sample_shim.h"
static void wx_update_tx_dim_sample(struct wx_q_vector *q_vector)
{
	struct dim_sample sample = {};

	dim_update_sample(q_vector->total_events,
			  q_vector->tx.total_packets,
			  q_vector->tx.total_bytes,
			  &sample);

	net_dim(&q_vector->tx.dim, &sample);
}