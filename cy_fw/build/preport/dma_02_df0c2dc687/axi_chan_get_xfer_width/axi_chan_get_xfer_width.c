#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__chip__dw__hdata__m_data_width;
  int64_t ext_ret_0;
} St_axi_chan_get_xfer_width;
St_axi_chan_get_xfer_width axi_chan_get_xfer_width(St_axi_chan_get_xfer_width s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__chip__dw__hdata__m_data_width, int64_t in_ext_ret_0, int64_t src, int64_t dst, int64_t len) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_max_width_v0_0 = in_chan__chip__dw__hdata__m_data_width;  s.ret ^= (((in_ext_ret_0)) ^ in_ret);
  return s;
}
