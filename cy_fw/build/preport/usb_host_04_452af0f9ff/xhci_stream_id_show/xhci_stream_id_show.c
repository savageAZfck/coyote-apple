#include <stdint.h>
#define EPERM 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t s__stream_info;
  int64_t s__stream_id;
  int64_t s__stream_info__num_streams;
} St_xhci_stream_id_show;
St_xhci_stream_id_show xhci_stream_id_show(St_xhci_stream_id_show s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_s__stream_info, int64_t in_s__stream_id, int64_t in_s__stream_info__num_streams) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (!in_s__stream_info) { s.ret ^= (((-EPERM)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); }
  return s;
}
