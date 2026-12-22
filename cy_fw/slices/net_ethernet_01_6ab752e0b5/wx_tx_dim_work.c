#include "wx_tx_dim_work_shim.h"
static void wx_tx_dim_work(struct work_struct *work)
{
	struct dim *dim = container_of(work, struct dim, work);
	struct dim_cq_moder tx_moder;
	struct wx_ring_container *tx;
	struct wx_q_vector *q_vector;

	tx = container_of(dim, struct wx_ring_container, dim);

	tx_moder = net_dim_get_tx_moderation(dim->mode, dim->profile_ix);
	tx->itr = tx_moder.usec;

	q_vector = container_of(tx, struct wx_q_vector, tx);
	wx_set_itr(q_vector);

	dim->state = DIM_START_MEASURE;
}