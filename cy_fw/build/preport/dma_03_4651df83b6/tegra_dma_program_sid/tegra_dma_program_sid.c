#include <stdint.h>
#define TEGRA_GPCDMA_MCSEQ_STREAM_ID0_MASK 0
#define TEGRA_GPCDMA_MCSEQ_STREAM_ID1_MASK 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tdc;
  int64_t tdc__regs__mc_seq;
  int64_t ext_ret_0;
} St_tegra_dma_program_sid;
St_tegra_dma_program_sid tegra_dma_program_sid(St_tegra_dma_program_sid s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tdc, int64_t in_tdc__regs__mc_seq, int64_t in_ext_ret_0, int64_t stream_id) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_reg_val_v0_0 = in_ext_ret_0; int64_t lv_reg_val_v1_1 = ((lv_reg_val_v0_0) & (~(TEGRA_GPCDMA_MCSEQ_STREAM_ID0_MASK))); int64_t lv_reg_val_v2_2 = ((lv_reg_val_v1_1) & (~(TEGRA_GPCDMA_MCSEQ_STREAM_ID1_MASK))); int64_t lv_reg_val_v3_3 = ((lv_reg_val_v2_2) | (((stream_id) & (TEGRA_GPCDMA_MCSEQ_STREAM_ID0_MASK) ))); int64_t lv_reg_val_v4_4 = ((lv_reg_val_v3_3) | (((stream_id) & (TEGRA_GPCDMA_MCSEQ_STREAM_ID1_MASK) )));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);
  return s;
}
