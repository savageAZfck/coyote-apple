#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t q__cq_head;
  int64_t q;
  int64_t q__cq_phase;
  int64_t ext_ret_0;
} St_apple_nvme_update_cq_head;
St_apple_nvme_update_cq_head apple_nvme_update_cq_head(St_apple_nvme_update_cq_head s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_q__cq_head, int64_t in_q, int64_t in_q__cq_phase, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_tmp_v0_0 = in_q__cq_head + 1;  if (lv_tmp_v0_0 == in_ext_ret_0) { s.q__cq_head ^= (((0)) ^ in_q__cq_head); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.q__cq_phase ^= ((((in_q__cq_phase) ^ (1))) ^ in_q__cq_phase);  } else { s.q__cq_head ^= (((lv_tmp_v0_0)) ^ in_q__cq_head); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  }
  return s;
}
