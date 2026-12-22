#include "ffa_api_version_get_shim.h"
static u32 ffa_api_version_get(void)
{
	return drv_info->version;
}