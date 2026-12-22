#include "wx_update_dim_sample_shim.h"
static void wx_update_dim_sample(struct wx_q_vector *q_vector)
{
	wx_update_rx_dim_sample(q_vector);
	wx_update_tx_dim_sample(q_vector);
}