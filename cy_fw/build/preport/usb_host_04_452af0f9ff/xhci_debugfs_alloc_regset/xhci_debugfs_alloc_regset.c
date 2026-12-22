#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t regset__list;
  int64_t xhci__regset_list;
  int64_t ext_ret_0;
} St_*xhci_debugfs_alloc_regset;
St_*xhci_debugfs_alloc_regset *xhci_debugfs_alloc_regset(St_*xhci_debugfs_alloc_regset s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_regset__list, int64_t in_xhci__regset_list, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; regset = in_ext_ret_0; if (!regset) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((regset)) ^ in_ret); }
  return s;
}
