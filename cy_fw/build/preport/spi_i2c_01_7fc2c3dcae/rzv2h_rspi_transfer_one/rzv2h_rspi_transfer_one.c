#include <stdint.h>
#define EAGAIN 0
#define SPI_TRANS_FAIL_NO_START 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t controller;
  int64_t spi;
  int64_t transfer;
  int64_t transfer__effective_speed_hz;
  int64_t controller__freq;
  int64_t transfer__len;
  int64_t controller__bytes_per_word;
  int64_t transfer__error;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_rzv2h_rspi_transfer_one;
St_rzv2h_rspi_transfer_one rzv2h_rspi_transfer_one(St_rzv2h_rspi_transfer_one s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_controller, int64_t in_spi, int64_t in_transfer, int64_t in_transfer__effective_speed_hz, int64_t in_controller__freq, int64_t in_transfer__len, int64_t in_controller__bytes_per_word, int64_t in_transfer__error, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_is_dma_v0_0 = in_ext_ret_0; int64_t lv_words_to_transfer_v0_1 = 0;  int64_t ret; s.transfer__effective_speed_hz ^= (((in_controller__freq)) ^ in_transfer__effective_speed_hz); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);int64_t lv_words_to_transfer_v1_2 = (in_transfer__len / in_controller__bytes_per_word);  if (lv_is_dma_v0_0) { ret = in_ext_ret_1;  } else { ret = in_ext_ret_2;  } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (lv_is_dma_v0_0 && ret == -EAGAIN) { s.transfer__error ^= (((SPI_TRANS_FAIL_NO_START)) ^ in_transfer__error);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((ret)) ^ in_ret);
  return s;
}
