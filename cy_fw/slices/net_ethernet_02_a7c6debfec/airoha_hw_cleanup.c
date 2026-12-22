#include "airoha_hw_cleanup_shim.h"
static void airoha_hw_cleanup(struct airoha_eth *eth)
{
	int i;

	for (i = 0; i < ARRAY_SIZE(eth->qdma); i++)
		airoha_qdma_cleanup(eth, &eth->qdma[i]);
	airoha_ppe_deinit(eth);
}