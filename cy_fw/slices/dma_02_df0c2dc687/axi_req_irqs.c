#include "axi_req_irqs_shim.h"
static int axi_req_irqs(struct platform_device *pdev, struct axi_dma_chip *chip)
{
	int irq_count = platform_irq_count(pdev);
	int ret;

	for (int i = 0; i < irq_count; i++) {
		chip->irq[i] = platform_get_irq(pdev, i);
		if (chip->irq[i] < 0)
			return chip->irq[i];
		ret = devm_request_irq(chip->dev, chip->irq[i], dw_axi_dma_interrupt,
				       IRQF_SHARED, KBUILD_MODNAME, chip);
		if (ret < 0)
			return ret;
	}

	return 0;
}