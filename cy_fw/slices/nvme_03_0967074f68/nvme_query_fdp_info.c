#include "nvme_query_fdp_info_shim.h"
static int nvme_query_fdp_info(struct nvme_ns *ns, struct nvme_ns_info *info)
{
	struct nvme_ns_head *head = ns->head;
	struct nvme_ctrl *ctrl = ns->ctrl;
	struct nvme_fdp_ruh_status *ruhs;
	struct nvme_fdp_config fdp;
	struct nvme_command c = {};
	size_t size;
	int i, ret;

	/*
	 * The FDP configuration is static for the lifetime of the namespace,
	 * so return immediately if we've already registered this namespace's
	 * streams.
	 */
	if (head->nr_plids)
		return 0;

	ret = nvme_get_features(ctrl, NVME_FEAT_FDP, info->endgid, NULL, 0,
				&fdp);
	if (ret) {
		dev_warn(ctrl->device, "FDP get feature status:0x%x\n", ret);
		return ret;
	}

	if (!(fdp.flags & FDPCFG_FDPE))
		return 0;

	ret = nvme_query_fdp_granularity(ctrl, info, fdp.fdpcidx);
	if (!info->runs)
		return ret;

	size = struct_size(ruhs, ruhsd, S8_MAX - 1);
	ruhs = kzalloc(size, GFP_KERNEL);
	if (!ruhs)
		return -ENOMEM;

	c.imr.opcode = nvme_cmd_io_mgmt_recv;
	c.imr.nsid = cpu_to_le32(head->ns_id);
	c.imr.mo = NVME_IO_MGMT_RECV_MO_RUHS;
	c.imr.numd = cpu_to_le32(nvme_bytes_to_numd(size));
	ret = nvme_submit_sync_cmd(ns->queue, &c, ruhs, size);
	if (ret) {
		dev_warn(ctrl->device, "FDP io-mgmt status:0x%x\n", ret);
		goto free;
	}

	head->nr_plids = le16_to_cpu(ruhs->nruhsd);
	if (!head->nr_plids)
		goto free;

	head->plids = kcalloc(head->nr_plids, sizeof(*head->plids),
			      GFP_KERNEL);
	if (!head->plids) {
		dev_warn(ctrl->device,
			 "failed to allocate %u FDP placement IDs\n",
			 head->nr_plids);
		head->nr_plids = 0;
		ret = -ENOMEM;
		goto free;
	}

	for (i = 0; i < head->nr_plids; i++)
		head->plids[i] = le16_to_cpu(ruhs->ruhsd[i].pid);
free:
	kfree(ruhs);
	return ret;
}