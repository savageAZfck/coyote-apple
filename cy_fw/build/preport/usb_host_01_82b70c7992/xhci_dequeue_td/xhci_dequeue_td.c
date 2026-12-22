#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ring__dequeue;
  int64_t td__end_trb;
  int64_t ring__deq_seg;
  int64_t td__end_seg;
  int64_t xhci;
  int64_t ring;
  int64_t td;
} St_xhci_dequeue_td;
St_xhci_dequeue_td xhci_dequeue_td(St_xhci_dequeue_td s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ring__dequeue, int64_t in_td__end_trb, int64_t in_ring__deq_seg, int64_t in_td__end_seg, int64_t in_xhci, int64_t in_ring, int64_t in_td, int64_t status) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.ring__dequeue ^= (((in_td__end_trb)) ^ in_ring__dequeue); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ring__deq_seg ^= (((in_td__end_seg)) ^ in_ring__deq_seg); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
