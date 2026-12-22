#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t seg;
  int64_t trb;
  int64_t seg__next;
  int64_t ring__first_seg;
  int64_t ext_ret_0;
} St_last_trb_on_ring;
St_last_trb_on_ring last_trb_on_ring(St_last_trb_on_ring s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_seg, int64_t in_trb, int64_t in_seg__next, int64_t in_ring__first_seg, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.ret ^= (((in_ext_ret_0 && (in_seg__next == in_ring__first_seg))) ^ in_ret);
  return s;
}
