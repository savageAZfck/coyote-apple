#include <stdint.h>
#define DMA_IN_PROGRESS 0
#define TEGRA_GPCDMA_CHAN_CSRE_PAUSE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tdc;
  int64_t tdc__regs__csre;
  int64_t tdc__status;
  int64_t ext_ret_0;
} St_tegra_dma_resume;
St_tegra_dma_resume tegra_dma_resume(St_tegra_dma_resume s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tdc, int64_t in_tdc__regs__csre, int64_t in_tdc__status, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_val_v0_0 = 0; int64_t lv_val_v1_1 = (in_ext_ret_0); int64_t lv_val_v2_2 = ((lv_val_v1_1) & (~TEGRA_GPCDMA_CHAN_CSRE_PAUSE));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.tdc__status ^= (((DMA_IN_PROGRESS)) ^ in_tdc__status); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); 
  return s;
}
