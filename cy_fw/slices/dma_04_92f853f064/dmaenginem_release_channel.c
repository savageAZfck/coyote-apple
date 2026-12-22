#include "dmaenginem_release_channel_shim.h"
static void dmaenginem_release_channel(void *chan)
{
	dma_release_channel(chan);
}