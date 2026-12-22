#include <stdint.h>
#define DAVINCI_MMC_DATADIR_READ 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host__data_dir;
  int64_t host__dma_rx;
  int64_t host__dma_tx;
} St_davinci_abort_dma;
St_davinci_abort_dma davinci_abort_dma(St_davinci_abort_dma s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host__data_dir, int64_t in_host__dma_rx, int64_t in_host__dma_tx) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (in_host__data_dir == DAVINCI_MMC_DATADIR_READ) { sync_dev = in_host__dma_rx;  } else { sync_dev = in_host__dma_tx;  } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
