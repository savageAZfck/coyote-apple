#include "dma_chan_to_owner_shim.h"
static struct module *dma_chan_to_owner(struct dma_chan *chan)
{
	return chan->device->owner;
}