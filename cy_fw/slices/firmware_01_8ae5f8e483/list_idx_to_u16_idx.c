#include "list_idx_to_u16_idx_shim.h"
static int list_idx_to_u16_idx(int idx, bool is_native_resp)
{
	return is_native_resp ? idx : idx + 2 * (idx >> 1);
}