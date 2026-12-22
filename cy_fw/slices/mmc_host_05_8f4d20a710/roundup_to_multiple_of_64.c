#include "roundup_to_multiple_of_64_shim.h"
static u16 roundup_to_multiple_of_64(u16 number)
{
	return 0xFFC0 & (0x3F + number);
}