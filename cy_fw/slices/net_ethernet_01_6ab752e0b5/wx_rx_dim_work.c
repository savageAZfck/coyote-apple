#include "wx_rx_dim_work_shim.h"
static void wx_rx_dim_work(struct work_struct *work)
{
	struct dim *dim = container_of(work, struct dim, work);
	struct dim_cq_moder rx_moder;
	struct wx_ring_container *rx;
	struct wx_q_vector *q_vector;

	rx = container_of(dim, struct wx_ring_container, dim);

	rx_moder = net_dim_get_rx_moderation(dim->mode, dim->profile_ix);
	rx->itr = rx_moder.usec;

	q_vector = container_of(rx, struct wx_q_vector, rx);
	wx_set_itr(q_vector);

	dim->state = DIM_START_MEASURE;
}