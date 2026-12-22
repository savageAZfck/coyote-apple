#include <stdint.h>
#define EINVAL 0
#define EPERM 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t file__stream_info;
  int64_t ubuf;
  int64_t file__stream_info__num_streams;
  int64_t file__stream_id;
  int64_t file__show_ring;
  int64_t file__stream_info__stream_rings;
  int64_t ext_ret_0;
} St_xhci_stream_id_write;
St_xhci_stream_id_write xhci_stream_id_write(St_xhci_stream_id_write s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_file__stream_info, int64_t in_ubuf, int64_t in_file__stream_info__num_streams, int64_t in_file__stream_id, int64_t in_file__show_ring, int64_t in_file__stream_info__stream_rings, int64_t in_ext_ret_0, int64_t count) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; int64_t			ret; int64_t			stream_id; if (!in_file__stream_info) { s.ret ^= (((-EPERM)) ^ in_ret); } else { ret = in_ext_ret_0; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { if (stream_id == 0 || stream_id >= in_file__stream_info__num_streams) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.file__stream_id ^= (((stream_id)) ^ in_file__stream_id); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.file__show_ring ^= (((in_file__stream_info__stream_rings[stream_id])) ^ in_file__show_ring); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((count)) ^ in_ret); } } }
  return s;
}
