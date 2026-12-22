#include "nvme_configure_atomic_write_shim.h"
static u32 nvme_configure_atomic_write(struct nvme_ns *ns,
		struct nvme_id_ns *id, struct queue_limits *lim, u32 bs)
{
	u32 atomic_bs, boundary = 0;

	/*
	 * We do not support an offset for the atomic boundaries.
	 */
	if (id->nabo)
		return bs;

	if ((id->nsfeat & NVME_NS_FEAT_ATOMICS) && id->nawupf) {
		/*
		 * Use the per-namespace atomic write unit when available.
		 */
		atomic_bs = (1 + le16_to_cpu(id->nawupf)) * bs;
		if (id->nabspf)
			boundary = (le16_to_cpu(id->nabspf) + 1) * bs;
	} else {
		if (ns->ctrl->awupf)
			dev_info_once(ns->ctrl->device,
				"AWUPF ignored, only NAWUPF accepted\n");
		atomic_bs = bs;
	}

	lim->atomic_write_hw_max = atomic_bs;
	lim->atomic_write_hw_boundary = boundary;
	lim->atomic_write_hw_unit_min = bs;
	lim->atomic_write_hw_unit_max = rounddown_pow_of_two(atomic_bs);
	lim->features |= BLK_FEAT_ATOMIC_WRITES;
	return atomic_bs;
}