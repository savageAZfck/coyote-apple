#include "ffa_notification_get_shim.h"
static int ffa_notification_get(u32 flags, struct ffa_notify_bitmaps *notify)
{
	ffa_value_t ret;
	u16 src_id = drv_info->vm_id;
	u16 cpu_id = smp_processor_id();
	u32 rec_vcpu_ids = PACK_NOTIFICATION_GET_RECEIVER_INFO(cpu_id, src_id);

	invoke_ffa_fn((ffa_value_t){
		  .a0 = FFA_NOTIFICATION_GET, .a1 = rec_vcpu_ids, .a2 = flags,
		  }, &ret);

	if (ret.a0 == FFA_ERROR)
		return ffa_to_linux_errno((int)ret.a2);
	else if (ret.a0 != FFA_SUCCESS)
		return -EINVAL; /* Something else went wrong. */

	if (flags & SECURE_PARTITION_BITMAP_ENABLE)
		notify->sp_map = PACK_NOTIFICATION_BITMAP(ret.a2, ret.a3);
	if (flags & NON_SECURE_VM_BITMAP_ENABLE)
		notify->vm_map = PACK_NOTIFICATION_BITMAP(ret.a4, ret.a5);
	if (flags & SPM_FRAMEWORK_BITMAP_ENABLE)
		notify->arch_map = SPM_FRAMEWORK_BITMAP(ret.a6);
	if (flags & NS_HYP_FRAMEWORK_BITMAP_ENABLE)
		notify->arch_map = PACK_NOTIFICATION_BITMAP(notify->arch_map,
							    ret.a7);

	return 0;
}