#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t device__dev_id;
  int64_t ext_ret_0;
} St_get_dma_id;
St_get_dma_id get_dma_id(St_get_dma_id s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_device__dev_id, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_rc_v0_0 = in_ext_ret_0;  if (lv_rc_v0_0 < 0) { s.ret ^= (((lv_rc_v0_0)) ^ in_ret); } else { s.device__dev_id ^= (((lv_rc_v0_0)) ^ in_device__dev_id); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); }
  return s;
}
