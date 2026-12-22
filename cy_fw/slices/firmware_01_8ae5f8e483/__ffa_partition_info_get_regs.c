#include "__ffa_partition_info_get_regs_shim.h"
static int
__ffa_partition_info_get_regs(u32 uuid0, u32 uuid1, u32 uuid2, u32 uuid3,
			      struct ffa_partition_info *buffer, int num_parts)
{
	u16 buf_sz, start_idx = 0, cur_idx, count = 0, tag = 0;
	struct ffa_partition_info *buf = buffer;
	ffa_value_t partition_info;

	do {
		__le64 *regs;
		int idx, nr_desc, buf_idx, regs_per_desc, max_desc;

		invoke_ffa_fn((ffa_value_t){
			      .a0 = FFA_PARTITION_INFO_GET_REGS,
			      .a1 = (u64)uuid1 << 32 | uuid0,
			      .a2 = (u64)uuid3 << 32 | uuid2,
			      .a3 = start_idx | tag << 16,
			      }, &partition_info);

		if (partition_info.a0 == FFA_ERROR)
			return ffa_to_linux_errno((int)partition_info.a2);

		if (!count)
			count = PARTITION_COUNT(partition_info.a2);
		if (!buffer || !num_parts) /* count only */
			return count;
		if (count > num_parts)
			return -EINVAL;

		cur_idx = CURRENT_INDEX(partition_info.a2);
		if (cur_idx < start_idx || cur_idx >= count)
			return -EINVAL;

		buf_sz = PARTITION_INFO_SZ(partition_info.a2);
		if (buf_sz % sizeof(*regs))
			return -EINVAL;

		regs_per_desc = buf_sz / sizeof(*regs);
		if (regs_per_desc < FFA_PART_INFO_GET_REGS_MIN_REGS_PER_DESC)
			return -EINVAL;

		nr_desc = cur_idx - start_idx + 1;
		max_desc = (FFA_PART_INFO_GET_REGS_NUM_REGS -
			    FFA_PART_INFO_GET_REGS_FIRST_REG) / regs_per_desc;
		if (nr_desc > max_desc)
			return -EINVAL;

		buf_idx = buf - buffer;
		if (buf_idx + nr_desc > num_parts)
			return -EINVAL;

		tag = UUID_INFO_TAG(partition_info.a2);

		regs = (void *)&partition_info.a3;
		for (idx = 0; idx < nr_desc; idx++, buf++) {
			union {
				uuid_t uuid;
				u64 regs[2];
			} uuid_regs = {
				.regs = {
					le64_to_cpu(*(regs + 1)),
					le64_to_cpu(*(regs + 2)),
					}
			};
			u64 val = *(u64 *)regs;

			buf->id = PART_INFO_ID(val);
			buf->exec_ctxt = PART_INFO_EXEC_CXT(val);
			buf->properties = PART_INFO_PROPERTIES(val);
			uuid_copy(&buf->uuid, &uuid_regs.uuid);
			regs += regs_per_desc;
		}
		start_idx = cur_idx + 1;

	} while (cur_idx < (count - 1));

	return count;
}