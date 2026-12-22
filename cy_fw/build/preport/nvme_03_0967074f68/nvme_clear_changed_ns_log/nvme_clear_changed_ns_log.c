#include <stdint.h>
#define NVME_MAX_CHANGED_NAMESPACES 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl;
  int64_t ctrl__device;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_clear_changed_ns_log;
St_nvme_clear_changed_ns_log nvme_clear_changed_ns_log(St_nvme_clear_changed_ns_log s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl, int64_t in_ctrl__device, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t log_size = NVME_MAX_CHANGED_NAMESPACES * sizeof(int64_t); ;int64_t lv_error_v0_0 = 0;  log = in_ext_ret_0; if (!log) { s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_error_v1_1 = (in_ext_ret_1);  if (lv_error_v1_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
