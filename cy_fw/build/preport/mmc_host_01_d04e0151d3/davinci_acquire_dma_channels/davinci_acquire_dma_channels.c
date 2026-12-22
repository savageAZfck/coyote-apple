#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host__dma_tx;
  int64_t host__mmc;
  int64_t host__dma_rx;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_davinci_acquire_dma_channels;
St_davinci_acquire_dma_channels davinci_acquire_dma_channels(St_davinci_acquire_dma_channels s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host__dma_tx, int64_t in_host__mmc, int64_t in_host__dma_rx, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.host__dma_tx ^= (((in_ext_ret_1)) ^ in_host__dma_tx); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (((in_host__dma_tx) < 0)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= ((((in_host__dma_tx))) ^ in_ret); } else { s.host__dma_rx ^= (((in_ext_ret_3)) ^ in_host__dma_rx); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (((in_host__dma_rx) < 0)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= ((((in_host__dma_rx))) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
