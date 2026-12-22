#include "sdhci_msm_complete_pwr_irq_wait_shim.h"
static inline void sdhci_msm_complete_pwr_irq_wait(
		struct sdhci_msm_host *msm_host)
{
	wake_up(&msm_host->pwr_irq_wait);
}