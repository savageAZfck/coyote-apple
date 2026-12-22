#include "ffa_probe_shim.h"
static int ffa_probe(struct platform_device *pdev)
{
	int ret;
	u32 buf_sz;
	size_t rxtx_min_bufsz = SZ_4K, rxtx_max_bufsz = 0, rxtx_bufsz;

	if (IS_BUILTIN(CONFIG_ARM_FFA_TRANSPORT) &&
	    is_protected_kvm_enabled() && !is_pkvm_initialized())
		return -EPROBE_DEFER;

	ret = ffa_transport_init(&invoke_ffa_fn);
	if (ret)
		return ret == -EOPNOTSUPP ? -ENODEV : ret;

	drv_info = kzalloc_obj(*drv_info);
	if (!drv_info)
		return -ENOMEM;
	platform_set_drvdata(pdev, drv_info);

	ret = ffa_version_check(&drv_info->version);
	if (ret) {
		if (ret == -EOPNOTSUPP)
			ret = -ENODEV;
		goto free_drv_info;
	}

	if (ffa_id_get(&drv_info->vm_id)) {
		pr_err("failed to obtain VM id for self\n");
		ret = -ENODEV;
		goto free_drv_info;
	}

	ret = ffa_features(FFA_FN_NATIVE(RXTX_MAP), 0, &buf_sz, NULL);
	if (!ret) {
		if (RXTX_MAP_MIN_BUFSZ(buf_sz) == 1)
			rxtx_min_bufsz = SZ_64K;
		else if (RXTX_MAP_MIN_BUFSZ(buf_sz) == 2)
			rxtx_min_bufsz = SZ_16K;
		else
			rxtx_min_bufsz = SZ_4K;

		rxtx_max_bufsz = RXTX_MAP_MAX_BUFSZ(buf_sz) * SZ_4K;
		if (rxtx_max_bufsz != 0 && rxtx_max_bufsz < rxtx_min_bufsz)
			rxtx_max_bufsz = rxtx_min_bufsz;
	}

	rxtx_bufsz = min_not_zero(PAGE_ALIGN(rxtx_min_bufsz), rxtx_max_bufsz);
	drv_info->rx_buffer = alloc_pages_exact(rxtx_bufsz, GFP_KERNEL);
	if (!drv_info->rx_buffer) {
		ret = -ENOMEM;
		goto free_drv_info;
	}

	drv_info->tx_buffer = alloc_pages_exact(rxtx_bufsz, GFP_KERNEL);
	if (!drv_info->tx_buffer) {
		ret = -ENOMEM;
		goto free_pages;
	}

	ret = ffa_rxtx_map(virt_to_phys(drv_info->tx_buffer),
			   virt_to_phys(drv_info->rx_buffer),
			   rxtx_bufsz / FFA_PAGE_SIZE);
	if (ret == -EINVAL && !rxtx_max_bufsz && rxtx_min_bufsz < rxtx_bufsz) {
		rxtx_bufsz = rxtx_min_bufsz;
		ret = ffa_rxtx_map(virt_to_phys(drv_info->tx_buffer),
				   virt_to_phys(drv_info->rx_buffer),
				   rxtx_bufsz / FFA_PAGE_SIZE);
	}
	if (ret) {
		pr_err("failed to register FFA RxTx buffers\n");
		goto free_pages;
	}
	drv_info->rxtx_bufsz = rxtx_bufsz;

	mutex_init(&drv_info->rx_lock);
	mutex_init(&drv_info->tx_lock);

	ffa_drvinfo_flags_init();

	ffa_notifications_setup();

	ret = ffa_setup_partitions();
	if (!ret)
		return ret;

	pr_err("failed to setup partitions\n");
	ffa_notifications_cleanup();
	ffa_rxtx_unmap();
free_pages:
	if (drv_info->tx_buffer)
		free_pages_exact(drv_info->tx_buffer, rxtx_bufsz);
	free_pages_exact(drv_info->rx_buffer, rxtx_bufsz);
free_drv_info:
	platform_set_drvdata(pdev, NULL);
	kfree(drv_info);
	drv_info = NULL;
	return ret;
}