#include "wx_napi_enable_all_shim.h"
void wx_napi_enable_all(struct wx *wx)
{
	struct wx_q_vector *q_vector;
	int q_idx;

	for (q_idx = 0; q_idx < wx->num_q_vectors; q_idx++) {
		q_vector = wx->q_vector[q_idx];

		INIT_WORK(&q_vector->rx.dim.work, wx_rx_dim_work);
		INIT_WORK(&q_vector->tx.dim.work, wx_tx_dim_work);
		q_vector->rx.dim.mode = DIM_CQ_PERIOD_MODE_START_FROM_CQE;
		q_vector->tx.dim.mode = DIM_CQ_PERIOD_MODE_START_FROM_CQE;
		napi_enable(&q_vector->napi);
	}
}