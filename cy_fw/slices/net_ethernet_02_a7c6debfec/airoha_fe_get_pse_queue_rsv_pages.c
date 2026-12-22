#include "airoha_fe_get_pse_queue_rsv_pages_shim.h"
static u32 airoha_fe_get_pse_queue_rsv_pages(struct airoha_eth *eth,
					     u32 port, u32 queue)
{
	airoha_fe_rmw(eth, REG_FE_PSE_QUEUE_CFG_WR,
		      PSE_CFG_PORT_ID_MASK | PSE_CFG_QUEUE_ID_MASK,
		      FIELD_PREP(PSE_CFG_PORT_ID_MASK, port) |
		      FIELD_PREP(PSE_CFG_QUEUE_ID_MASK, queue));

	return airoha_fe_get(eth, REG_FE_PSE_QUEUE_CFG_VAL,
			     PSE_CFG_OQ_RSV_MASK);
}