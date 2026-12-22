#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__ctrl;
  int64_t dev__tagset;
  int64_t dev;
  int64_t dev__shutdown_lock;
  int64_t dev__online_queues;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_pci_update_nr_queues;
St_nvme_pci_update_nr_queues nvme_pci_update_nr_queues(St_nvme_pci_update_nr_queues s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__ctrl, int64_t in_dev__tagset, int64_t in_dev, int64_t in_dev__shutdown_lock, int64_t in_dev__online_queues, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (!in_dev__ctrl.tagset) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((1)) ^ in_ret); } else { if (!in_ext_ret_1) { s.ret ^= (((0)) ^ in_ret); } else { if (!in_dev__online_queues) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((1)) ^ in_ret); } } }
  return s;
}
