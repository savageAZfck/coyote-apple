#include "ffa_mode_32bit_set_shim.h"
static void ffa_mode_32bit_set(struct ffa_device *dev)
{
	dev->mode_32bit = true;
}