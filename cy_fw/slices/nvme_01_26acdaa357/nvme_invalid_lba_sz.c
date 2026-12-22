#include "nvme_invalid_lba_sz_shim.h"
static bool nvme_invalid_lba_sz(u64 nsze, signed int shift, sector_t *capacity)
{
	return check_shl_overflow(nsze, shift, capacity);
}