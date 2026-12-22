#include "wx_set_itr_shim.h"
static void wx_set_itr(struct wx_q_vector *q_vector)
{
	struct wx *wx = q_vector->wx;
	u32 new_itr;

	if (!wx->adaptive_itr)
		return;

	/* use the smallest value of new ITR delay calculations */
	new_itr = min(q_vector->rx.itr, q_vector->tx.itr);
	new_itr <<= 2;

	if (new_itr != q_vector->itr) {
		/* save the algorithm value here */
		q_vector->itr = new_itr;

		if (wx->pdev->is_virtfn)
			wx_write_eitr_vf(q_vector);
		else
			wx_write_eitr(q_vector);
	}
}