#include <stdint.h>
#define NVME_AEN_SUPPORTED 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl__oaes;
  int64_t ctrl;
  int64_t ctrl__device;
  int64_t ctrl__async_event_work;
  int64_t ext_ret_0;
} St_nvme_enable_aen;
St_nvme_enable_aen nvme_enable_aen(St_nvme_enable_aen s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl__oaes, int64_t in_ctrl, int64_t in_ctrl__device, int64_t in_ctrl__async_event_work, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_result_v0_0 = 0; int64_t lv_supported_aens_v0_1 = in_ctrl__oaes & NVME_AEN_SUPPORTED; int64_t lv_status_v0_2 = 0;  if (!lv_supported_aens_v0_1) { s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_status_v1_3 = (in_ext_ret_0);  if (lv_status_v1_3) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
