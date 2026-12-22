#include "davinci_mmcsd_resume_shim.h"
static int davinci_mmcsd_resume(struct device *dev)
{
	struct mmc_davinci_host *host = dev_get_drvdata(dev);
	int ret;

	ret = clk_enable(host->clk);
	if (ret)
		return ret;

	mmc_davinci_reset_ctrl(host, 0);

	return 0;
}