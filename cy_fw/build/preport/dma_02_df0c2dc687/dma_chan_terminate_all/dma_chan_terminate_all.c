#include <stdint.h>
#define DMAC_CHAN_EN_SHIFT 0
#define DMA_MEM_TO_DEV 0
#define DMA_MEM_TO_MEM 0
#define ETIMEDOUT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dchan__id;
  int64_t dchan;
  int64_t dchan__chip__regs;
  int64_t dchan__direction;
  int64_t dchan__vc;
  int64_t dchan__cyclic;
  int64_t ext_ret_0;
} St_dma_chan_terminate_all;
St_dma_chan_terminate_all dma_chan_terminate_all(St_dma_chan_terminate_all s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dchan__id, int64_t in_dchan, int64_t in_dchan__chip__regs, int64_t in_dchan__direction, int64_t in_dchan__vc, int64_t in_dchan__cyclic, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_chan_active_v0_0 = (1 << (in_dchan__id)) << DMAC_CHAN_EN_SHIFT; int64_t lv_flags_v0_1 = 0; int64_t lv_val_v0_2 = 0;  int64_t ret; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); ret = in_ext_ret_0; if (ret == -ETIMEDOUT) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_dchan__direction != DMA_MEM_TO_MEM) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_dchan__direction == DMA_MEM_TO_DEV) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.dchan__cyclic ^= (((0)) ^ in_dchan__cyclic); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);
  return s;
}
