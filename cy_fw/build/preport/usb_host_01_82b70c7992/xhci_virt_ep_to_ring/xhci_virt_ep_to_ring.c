#include <stdint.h>
#define EP_HAS_STREAMS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ep__ep_state;
  int64_t ep__ring;
  int64_t ep__stream_info;
  int64_t ep__stream_info__num_streams;
  int64_t xhci;
  int64_t ep__vdev__slot_id;
  int64_t ep__ep_index;
  int64_t ep__stream_info__stream_rings;
} St_*xhci_virt_ep_to_ring;
St_*xhci_virt_ep_to_ring *xhci_virt_ep_to_ring(St_*xhci_virt_ep_to_ring s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ep__ep_state, int64_t in_ep__ring, int64_t in_ep__stream_info, int64_t in_ep__stream_info__num_streams, int64_t in_xhci, int64_t in_ep__vdev__slot_id, int64_t in_ep__ep_index, int64_t in_ep__stream_info__stream_rings, int64_t stream_id) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (!(in_ep__ep_state & EP_HAS_STREAMS)) { s.ret ^= (((in_ep__ring)) ^ in_ret); } else { if (!in_ep__stream_info) { s.ret ^= (((0)) ^ in_ret); } else { if (stream_id == 0 || stream_id >= in_ep__stream_info__num_streams) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.ret ^= (((in_ep__stream_info__stream_rings[stream_id])) ^ in_ret); } } }
  return s;
}
