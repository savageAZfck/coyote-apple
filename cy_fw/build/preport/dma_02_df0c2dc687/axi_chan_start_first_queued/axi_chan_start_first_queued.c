#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__vc;
  int64_t chan;
  int64_t vd__tx;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_axi_chan_start_first_queued;
St_axi_chan_start_first_queued axi_chan_start_first_queued(St_axi_chan_start_first_queued s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__vc, int64_t in_chan, int64_t in_vd__tx, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; vd = in_ext_ret_0; if (!vd) { s.ret ^= (((0)) ^ in_ret); } else { desc = in_ext_ret_1; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
