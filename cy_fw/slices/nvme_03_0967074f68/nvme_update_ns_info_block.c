#include "nvme_update_ns_info_block_shim.h"
static int nvme_update_ns_info_block(struct nvme_ns *ns,
		struct nvme_ns_info *info)
{
	struct queue_limits lim;
	struct nvme_id_ns_nvm *nvm = NULL;
	struct nvme_zone_info zi = {};
	struct nvme_id_ns *id;
	unsigned int memflags;
	sector_t capacity;
	unsigned lbaf;
	int ret;

	ret = nvme_identify_ns(ns->ctrl, info->nsid, &id);
	if (ret)
		return ret;

	if (id->ncap == 0) {
		/* namespace not allocated or attached */
		info->is_removed = true;
		ret = -ENXIO;
		goto out;
	}
	lbaf = nvme_lbaf_index(id->flbas);

	if (nvme_id_cns_ok(ns->ctrl, NVME_ID_CNS_CS_NS)) {
		ret = nvme_identify_ns_nvm(ns->ctrl, info->nsid, &nvm);
		if (ret < 0)
			goto out;
	}

	if (IS_ENABLED(CONFIG_BLK_DEV_ZONED) &&
	    ns->head->ids.csi == NVME_CSI_ZNS) {
		ret = nvme_query_zone_info(ns, lbaf, &zi);
		if (ret < 0)
			goto out;
	}

	if (ns->ctrl->ctratt & NVME_CTRL_ATTR_FDPS) {
		ret = nvme_query_fdp_info(ns, info);
		if (ret < 0)
			goto out;
	}

	if (id->lbaf[lbaf].ds < SECTOR_SHIFT ||
	    check_shl_overflow(le64_to_cpu(id->nsze),
			       id->lbaf[lbaf].ds - SECTOR_SHIFT,
			       &capacity)) {
		dev_warn_once(ns->ctrl->device,
			"invalid LBA data size %u, skipping namespace\n",
			id->lbaf[lbaf].ds);
		ret = -ENODEV;
		goto out;
	}

	lim = queue_limits_start_update(ns->disk->queue);

	memflags = blk_mq_freeze_queue(ns->disk->queue);
	ns->head->lba_shift = id->lbaf[lbaf].ds;
	ns->head->nuse = le64_to_cpu(id->nuse);
	nvme_set_ctrl_limits(ns->ctrl, &lim, false);
	nvme_configure_metadata(ns->ctrl, ns->head, id, nvm, info);
	nvme_set_chunk_sectors(ns, id, &lim);
	if (!nvme_update_disk_info(ns, id, nvm, &lim))
		capacity = 0;

	if (IS_ENABLED(CONFIG_BLK_DEV_ZONED) &&
	    ns->head->ids.csi == NVME_CSI_ZNS)
		nvme_update_zone_info(ns, &lim, &zi);

	if ((ns->ctrl->vwc & NVME_CTRL_VWC_PRESENT) && !info->no_vwc)
		lim.features |= BLK_FEAT_WRITE_CACHE | BLK_FEAT_FUA;
	else
		lim.features &= ~(BLK_FEAT_WRITE_CACHE | BLK_FEAT_FUA);

	if (info->is_rotational)
		lim.features |= BLK_FEAT_ROTATIONAL;

	/*
	 * Register a metadata profile for PI, or the plain non-integrity NVMe
	 * metadata masquerading as Type 0 if supported, otherwise reject block
	 * I/O to namespaces with metadata except when the namespace supports
	 * PI, as it can strip/insert in that case.
	 */
	if (!nvme_init_integrity(ns->head, &lim, info))
		capacity = 0;

	lim.max_write_streams = ns->head->nr_plids;
	if (lim.max_write_streams)
		lim.write_stream_granularity = min(info->runs, U32_MAX);
	else
		lim.write_stream_granularity = 0;

	/*
	 * Only set the DEAC bit if the device guarantees that reads from
	 * deallocated data return zeroes.  While the DEAC bit does not
	 * require that, it must be a no-op if reads from deallocated data
	 * do not return zeroes.
	 */
	if ((id->dlfeat & 0x7) == 0x1 && (id->dlfeat & (1 << 3))) {
		ns->head->features |= NVME_NS_DEAC;
		lim.max_hw_wzeroes_unmap_sectors = lim.max_write_zeroes_sectors;
	}

	ret = queue_limits_commit_update(ns->disk->queue, &lim);
	if (ret) {
		blk_mq_unfreeze_queue(ns->disk->queue, memflags);
		goto out;
	}

	set_capacity_and_notify(ns->disk, capacity);
	set_disk_ro(ns->disk, nvme_ns_is_readonly(ns, info));
	set_bit(NVME_NS_READY, &ns->flags);
	blk_mq_unfreeze_queue(ns->disk->queue, memflags);

	if (blk_queue_is_zoned(ns->queue)) {
		ret = blk_revalidate_disk_zones(ns->disk);
		if (ret && !nvme_first_scan(ns->disk))
			goto out;
	}

	ret = 0;
out:
	kfree(nvm);
	kfree(id);
	return ret;
}