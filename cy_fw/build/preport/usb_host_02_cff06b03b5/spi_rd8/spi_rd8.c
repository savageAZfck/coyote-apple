#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t hcd__tx__data;
  int64_t hcd__rx__data;
  int64_t hcd;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_spi_rd8;
St_spi_rd8 spi_rd8(St_spi_rd8 s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_hcd__tx__data, int64_t in_hcd__rx__data, int64_t in_hcd, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t reg) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; struct spi_transfer transfer; struct spi_message msg; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); in_hcd__tx__data[0] =
		(in_ext_ret_0 |
		 in_ext_ret_1); transfer.tx_buf = in_hcd__tx__data; transfer.rx_buf = in_hcd__rx__data; transfer.len = 2; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((in_hcd__rx__data[1])) ^ in_ret);
  return s;
}
