#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t rspi;
  int64_t transfer__tx_buf;
  int64_t transfer__rx_buf;
  int64_t ext_ret_0;
} St_rzv2h_rspi_transfer_pio;
St_rzv2h_rspi_transfer_pio rzv2h_rspi_transfer_pio(St_rzv2h_rspi_transfer_pio s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_rspi, int64_t in_transfer__tx_buf, int64_t in_transfer__rx_buf, int64_t in_ext_ret_0, int64_t words_to_transfer) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_i_v0_0 = 0;  int64_t ret = 0; for(lv_i_v0_0 = 0; lv_i_v0_0 < words_to_transfer; lv_i_v0_0++) {
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);

		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);

		ret = in_ext_ret_0;
		if(ret)
			break;
	} s.ret ^= (((ret)) ^ in_ret);
  return s;
}
