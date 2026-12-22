#include <stdint.h>
#define BITS_PER_BYTE 0
#define ETIMEDOUT 0
#define MSEC_PER_SEC 0
#define UINT_MAX 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dws__dma_completion;
  int64_t dws__ctlr__dev;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_dw_spi_dma_wait;
St_dw_spi_dma_wait dw_spi_dma_wait(St_dw_spi_dma_wait s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dws__dma_completion, int64_t in_dws__ctlr__dev, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t len, int64_t speed) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_ms_v0_0 = 0; int64_t lv_ms_v1_1 = (len * MSEC_PER_SEC * BITS_PER_BYTE);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_ms_v2_2 = ((lv_ms_v1_1) + (lv_ms_v1_1 + 200));  if (lv_ms_v2_2 > UINT_MAX) {int64_t lv_ms_v3_3 = (UINT_MAX);   } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_ms_v4_4 = (in_ext_ret_1);  if (lv_ms_v4_4 == 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-ETIMEDOUT)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); }
  return s;
}
