#include "soc64_async_callback_shim.h"
static void soc64_async_callback(void *ptr)
{
	if (ptr)
		complete(ptr);
}