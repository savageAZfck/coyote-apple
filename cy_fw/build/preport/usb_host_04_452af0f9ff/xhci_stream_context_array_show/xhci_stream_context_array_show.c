#include <stdint.h>
#define EPERM 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t s__stream_info;
  int64_t s__stream_info__num_streams;
  int64_t s__stream_info__num_stream_ctxs;
  int64_t s__stream_info__stream_ctx_array;
  int64_t s__stream_info__ctx_array_dma;
  int64_t stream_ctx__stream_ring;
  int64_t ext_ret_0;
} St_xhci_stream_context_array_show;
St_xhci_stream_context_array_show xhci_stream_context_array_show(St_xhci_stream_context_array_show s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_s__stream_info, int64_t in_s__stream_info__num_streams, int64_t in_s__stream_info__num_stream_ctxs, int64_t in_s__stream_info__stream_ctx_array, int64_t in_s__stream_info__ctx_array_dma, int64_t in_stream_ctx__stream_ring, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; int64_t		dma; int64_t			id; if (!in_s__stream_info) { s.ret ^= (((-EPERM)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); for(id = 0; id < in_s__stream_info__num_stream_ctxs; id++) {
		stream_ctx = in_s__stream_info__stream_ctx_array + id;
		dma = in_s__stream_info__ctx_array_dma + id * 16;
		if(id < in_s__stream_info__num_streams)
			s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		else
			in_ext_ret_0;
	} s.ret ^= (((0)) ^ in_ret); }
  return s;
}
