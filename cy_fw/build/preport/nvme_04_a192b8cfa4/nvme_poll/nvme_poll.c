#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t hctx__flags;
  int64_t hctx;
  int64_t hctx__cq_poll_lock;
  int64_t iob;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_nvme_poll;
St_nvme_poll nvme_poll(St_nvme_poll s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_hctx__flags, int64_t in_hctx, int64_t in_hctx__cq_poll_lock, int64_t in_iob, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_found_v0_0 = 0;  if (!in_ext_ret_0 ||
	    !in_ext_ret_1) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_found_v1_1 = (in_ext_ret_2);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((lv_found_v1_1)) ^ in_ret); }
  return s;
}
