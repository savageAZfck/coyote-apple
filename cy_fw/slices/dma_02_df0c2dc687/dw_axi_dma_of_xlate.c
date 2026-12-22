#include "dw_axi_dma_of_xlate_shim.h"
static struct dma_chan *dw_axi_dma_of_xlate(struct of_phandle_args *dma_spec,
					    struct of_dma *ofdma)
{
	unsigned int handshake = dma_spec->args[0];
	struct dw_axi_dma *dw = ofdma->of_dma_data;
	struct axi_dma_chan *chan = NULL;
	struct dma_chan *dchan;

	if (dw->hdata->use_handshake_as_channel_number) {
		if (handshake >= dw->hdata->nr_channels)
			return NULL;

		chan = &dw->chan[handshake];
		dchan = dma_get_slave_channel(&chan->vc.chan);
	} else {
		dchan = dma_get_any_slave_channel(&dw->dma);
	}

	if (!dchan)
		return NULL;

	if (!chan)
		chan = dchan_to_axi_dma_chan(dchan);
	chan->hw_handshake_num = handshake;
	return dchan;
}