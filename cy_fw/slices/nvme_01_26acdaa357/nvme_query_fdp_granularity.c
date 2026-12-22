#include "nvme_query_fdp_granularity_shim.h"
static int nvme_query_fdp_granularity(struct nvme_ctrl *ctrl,
				      struct nvme_ns_info *info, u8 fdp_idx)
{
	struct nvme_fdp_config_log hdr, *h;
	struct nvme_fdp_config_desc *desc;
	size_t size = sizeof(hdr);
	void *log, *end;
	int i, n, ret;

	ret = nvme_get_log_lsi(ctrl, 0, NVME_LOG_FDP_CONFIGS, 0,
			       NVME_CSI_NVM, &hdr, size, 0, info->endgid);
	if (ret) {
		dev_warn(ctrl->device,
			 "FDP configs log header status:0x%x endgid:%d\n", ret,
			 info->endgid);
		return ret;
	}

	size = le32_to_cpu(hdr.sze);
	if (size > PAGE_SIZE * MAX_ORDER_NR_PAGES) {
		dev_warn(ctrl->device, "FDP config size too large:%zu\n",
			 size);
		return 0;
	}

	h = kvmalloc(size, GFP_KERNEL);
	if (!h)
		return -ENOMEM;

	ret = nvme_get_log_lsi(ctrl, 0, NVME_LOG_FDP_CONFIGS, 0,
			       NVME_CSI_NVM, h, size, 0, info->endgid);
	if (ret) {
		dev_warn(ctrl->device,
			 "FDP configs log status:0x%x endgid:%d\n", ret,
			 info->endgid);
		goto out;
	}

	n = le16_to_cpu(h->numfdpc) + 1;
	if (fdp_idx >= n) {
		dev_warn(ctrl->device, "FDP index:%d out of range:%d\n",
			 fdp_idx, n);
		/* Proceed without registering FDP streams */
		ret = 0;
		goto out;
	}

	log = h + 1;
	desc = log;
	end = log + size - sizeof(*h);
	for (i = 0; i < fdp_idx; i++) {
		u16 dsze = le16_to_cpu(desc->dsze);

		if (!dsze || log + dsze > end) {
			dev_warn(ctrl->device,
				 "FDP invalid config descriptor at index %d\n", i);
			ret = 0;
			goto out;
		}
		log += dsze;
		desc = log;
	}

	if (le32_to_cpu(desc->nrg) > 1) {
		dev_warn(ctrl->device, "FDP NRG > 1 not supported\n");
		ret = 0;
		goto out;
	}

	info->runs = le64_to_cpu(desc->runs);
out:
	kvfree(h);
	return ret;
}