#include "nvme_aer_type_shim.h"
static u32 nvme_aer_type(u32 result)
{
	return result & 0x7;
}