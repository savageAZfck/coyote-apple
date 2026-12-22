#include "tegra_xusb_setup_wakeup_shim.h"
static int tegra_xusb_setup_wakeup(struct platform_device *pdev, struct tegra_xusb *tegra)
{
	unsigned int i;

	if (tegra->soc->max_num_wakes == 0)
		return 0;

	tegra->wake_irqs = devm_kcalloc(tegra->dev,
					tegra->soc->max_num_wakes,
					sizeof(*tegra->wake_irqs), GFP_KERNEL);
	if (!tegra->wake_irqs)
		return -ENOMEM;

	/*
	 * USB wake events are independent of each other, so it is not necessary for a platform
	 * to utilize all wake-up events supported for a given device. The USB host can operate
	 * even if wake-up events are not defined or fail to be configured. Therefore, we only
	 * return critical errors, such as -ENOMEM.
	 */
	for (i = 0; i < tegra->soc->max_num_wakes; i++) {
		struct irq_data *data;

		tegra->wake_irqs[i] = platform_get_irq_optional(pdev, i + WAKE_IRQ_START_INDEX);
		if (tegra->wake_irqs[i] < 0)
			break;

		data = irq_get_irq_data(tegra->wake_irqs[i]);
		if (!data) {
			dev_warn(tegra->dev, "get wake event %d irq data fail\n", i);
			break;
		}

		irq_set_irq_type(tegra->wake_irqs[i], irqd_get_trigger_type(data));
	}

	tegra->num_wakes = i;
	dev_dbg(tegra->dev, "setup %d wake events\n", tegra->num_wakes);

	return 0;
}