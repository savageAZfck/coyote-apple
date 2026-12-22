#include "wx_write_eitr_shim.h"
void wx_write_eitr(struct wx_q_vector *q_vector)
{
	struct wx *wx = q_vector->wx;
	int v_idx = q_vector->v_idx;
	u32 itr_reg;

	switch (wx->mac.type) {
	case wx_mac_sp:
		itr_reg = q_vector->itr & WX_SP_MAX_EITR;
		break;
	case wx_mac_aml:
	case wx_mac_aml40:
		itr_reg = (q_vector->itr >> 3) & WX_AML_MAX_EITR;
		break;
	default:
		itr_reg = q_vector->itr & WX_EM_MAX_EITR;
		break;
	}

	itr_reg |= WX_PX_ITR_CNT_WDIS;

	wr32(wx, WX_PX_ITR(v_idx), itr_reg);
}