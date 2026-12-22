#include "nvme_aer_subtype_shim.h"
static u32 nvme_aer_subtype(u32 result)
{
	return (result & 0xff00) >> 8;
}