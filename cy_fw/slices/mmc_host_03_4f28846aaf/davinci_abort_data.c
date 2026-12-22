#include "davinci_abort_data_shim.h"
static void
davinci_abort_data(struct mmc_davinci_host *host, struct mmc_data *data)
{
	mmc_davinci_reset_ctrl(host, 1);
	mmc_davinci_reset_ctrl(host, 0);
	if (!host->do_dma)
		sg_miter_stop(&host->sg_miter);
}