#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chip__dw__hdata__nr_channels;
  int64_t chip__dw__chan;
  int64_t chip__dev;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_axi_dma_hw_init;
St_axi_dma_hw_init axi_dma_hw_init(St_axi_dma_hw_init s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chip__dw__hdata__nr_channels, int64_t in_chip__dw__chan, int64_t in_chip__dev, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t ret;int64_t lv_i_v0_0 = 0;  for(lv_i_v0_0 = 0; lv_i_v0_0 < in_chip__dw__hdata__nr_channels; lv_i_v0_0++) {
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
	} ret = in_ext_ret_1; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
