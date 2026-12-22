#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t vub300__kref;
  int64_t vub300__pollwork;
  int64_t ext_ret_0;
} St_vub300_queue_poll_work;
St_vub300_queue_poll_work vub300_queue_poll_work(St_vub300_queue_poll_work s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_vub300__kref, int64_t in_vub300__pollwork, int64_t in_ext_ret_0, int64_t delay) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_ext_ret_0) { s.ret ^= (((in_ret)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
