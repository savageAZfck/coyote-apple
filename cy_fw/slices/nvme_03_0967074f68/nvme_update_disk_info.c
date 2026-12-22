#include "nvme_update_disk_info_shim.h"
static bool nvme_update_disk_info(struct nvme_ns *ns, struct nvme_id_ns *id,
		struct nvme_id_ns_nvm *nvm, struct queue_limits *lim)
{
	struct nvme_ns_head *head = ns->head;
	struct nvme_ctrl *ctrl = ns->ctrl;
	u32 bs = 1U << head->lba_shift;
	u32 atomic_bs, phys_bs, io_opt = 0;
	u32 npdg = 1, npda = 1;
	bool valid = true;
	u8 optperf;

	/*
	 * The block layer can't support LBA sizes larger than the page size
	 * or smaller than a sector size yet, so catch this early and don't
	 * allow block I/O.
	 */
	if (blk_validate_block_size(bs)) {
		bs = (1 << 9);
		valid = false;
	}

	phys_bs = bs;
	atomic_bs = nvme_configure_atomic_write(ns, id, lim, bs);

	optperf = id->nsfeat >> NVME_NS_FEAT_OPTPERF_SHIFT;
	if (ctrl->vs >= NVME_VS(2, 1, 0))
		optperf &= NVME_NS_FEAT_OPTPERF_MASK_2_1;
	else
		optperf &= NVME_NS_FEAT_OPTPERF_MASK;
	if (optperf) {
		/* NPWG = Namespace Preferred Write Granularity */
		phys_bs = bs * (1 + le16_to_cpu(id->npwg));
		/* NOWS = Namespace Optimal Write Size */
		if (id->nows)
			io_opt = bs * (1 + le16_to_cpu(id->nows));
	}

	/*
	 * Linux filesystems assume writing a single physical block is
	 * an atomic operation. Hence limit the physical block size to the
	 * value of the Atomic Write Unit Power Fail parameter.
	 */
	lim->logical_block_size = bs;
	lim->physical_block_size = min(phys_bs, atomic_bs);
	lim->io_min = phys_bs;
	lim->io_opt = io_opt;
	if ((ctrl->quirks & NVME_QUIRK_DEALLOCATE_ZEROES) &&
	    (ctrl->oncs & NVME_CTRL_ONCS_DSM))
		lim->max_write_zeroes_sectors = UINT_MAX;
	else
		lim->max_write_zeroes_sectors = ctrl->max_zeroes_sectors;

	if (ctrl->dmrsl && ctrl->dmrsl <= nvme_sect_to_lba(ns->head, UINT_MAX))
		lim->max_hw_discard_sectors =
			nvme_lba_to_sect(ns->head, ctrl->dmrsl);
	else if (ctrl->oncs & NVME_CTRL_ONCS_DSM)
		lim->max_hw_discard_sectors = UINT_MAX;
	else
		lim->max_hw_discard_sectors = 0;

	/*
	 * NVMe namespaces advertise both a preferred deallocate granularity
	 * (for a discard length) and alignment (for a discard starting offset).
	 * However, Linux block devices advertise a single discard_granularity.
	 * From NVM Command Set specification 1.1 section 5.2.2, the NPDGL/NPDAL
	 * fields in the NVM Command Set Specific Identify Namespace structure
	 * are preferred to NPDG/NPDA in the Identify Namespace structure since
	 * they can represent larger values. However, NPDGL or NPDAL may be 0 if
	 * unsupported. NPDG and NPDA are 0's based.
	 * From Figure 115 of NVM Command Set specification 1.1, NPDGL and NPDAL
	 * are supported if the high bit of OPTPERF is set. NPDG is supported if
	 * the low bit of OPTPERF is set. NPDA is supported if either is set.
	 * NPDG should be a multiple of NPDA, and likewise NPDGL should be a
	 * multiple of NPDAL, but the spec doesn't say anything about NPDG vs.
	 * NPDAL or NPDGL vs. NPDA. So compute the maximum instead of assuming
	 * NPDG(L) is the larger. If neither NPDG, NPDGL, NPDA, nor NPDAL are
	 * supported, default the discard_granularity to the logical block size.
	 */
	if (optperf & 0x2 && nvm && nvm->npdgl)
		npdg = le32_to_cpu(nvm->npdgl);
	else if (optperf & 0x1)
		npdg = from0based(id->npdg);
	if (optperf & 0x2 && nvm && nvm->npdal)
		npda = le32_to_cpu(nvm->npdal);
	else if (optperf)
		npda = from0based(id->npda);
	if (check_mul_overflow(max(npdg, npda), lim->logical_block_size,
			       &lim->discard_granularity))
		lim->discard_granularity = lim->logical_block_size;

	if (ctrl->dmrl)
		lim->max_discard_segments = ctrl->dmrl;
	else
		lim->max_discard_segments = NVME_DSM_MAX_RANGES;
	return valid;
}