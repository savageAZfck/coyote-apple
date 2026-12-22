#include "__do_sched_recv_cb_shim.h"
static void __do_sched_recv_cb(u16 part_id, u16 vcpu, bool is_per_vcpu)
{
	struct ffa_dev_part_info *partition = NULL, *tmp;
	ffa_sched_recv_cb callback;
	struct list_head *phead;
	void *cb_data;

	phead = xa_load(&drv_info->partition_info, part_id);
	if (!phead) {
		pr_err("%s: Invalid partition ID 0x%x\n", __func__, part_id);
		return;
	}

	list_for_each_entry_safe(partition, tmp, phead, node) {
		read_lock(&partition->rw_lock);
		callback = partition->callback;
		cb_data = partition->cb_data;
		read_unlock(&partition->rw_lock);

		if (callback)
			callback(vcpu, is_per_vcpu, cb_data);
	}
}