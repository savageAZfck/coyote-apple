#include "ffa_remove_shim.h"
static void ffa_remove(struct platform_device *pdev)
{
	struct ffa_drv_info *info = platform_get_drvdata(pdev);

	ffa_notifications_cleanup();
	ffa_partitions_cleanup();
	ffa_rxtx_unmap();
	free_pages_exact(info->tx_buffer, info->rxtx_bufsz);
	free_pages_exact(info->rx_buffer, info->rxtx_bufsz);
	kfree(info);
	platform_set_drvdata(pdev, NULL);
	drv_info = NULL;
}