#include "wx_napi_disable_all_shim.h"
void wx_napi_disable_all(struct wx *wx)
{
	struct wx_q_vector *q_vector;
	int q_idx;

	for (q_idx = 0; q_idx < wx->num_q_vectors; q_idx++) {
		q_vector = wx->q_vector[q_idx];
		napi_disable(&q_vector->napi);
		disable_work_sync(&q_vector->rx.dim.work);
		disable_work_sync(&q_vector->tx.dim.work);
	}
}