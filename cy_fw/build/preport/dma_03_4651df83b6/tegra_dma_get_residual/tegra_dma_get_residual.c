#include <stdint.h>
#define TEGRA_GPCDMA_STATUS_ISE_EOC 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tdc;
  int64_t tdc__regs__wxfer;
  int64_t tdc__regs__status;
  int64_t tdc__bytes_xfer;
  int64_t tdc__sg_idx;
  int64_t tdc__bytes_req;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_tegra_dma_get_residual;
St_tegra_dma_get_residual tegra_dma_get_residual(St_tegra_dma_get_residual s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tdc, int64_t in_tdc__regs__wxfer, int64_t in_tdc__regs__status, int64_t in_tdc__bytes_xfer, int64_t in_tdc__sg_idx, int64_t in_tdc__bytes_req, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_bytes_xfer_v0_0 = 0; int64_t lv_residual_v0_1 = 0; int64_t lv_wcount_v0_2 = 0; int64_t lv_status_v0_3 = 0; int64_t lv_wcount_v1_4 = (in_ext_ret_0); int64_t lv_status_v1_5 = (in_ext_ret_1);  if (lv_status_v1_5 & TEGRA_GPCDMA_STATUS_ISE_EOC) {int64_t lv_wcount_v2_6 = (0);   } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_bytes_xfer_v1_7 = (in_tdc__bytes_xfer +
		     in_tdc[in_tdc__sg_idx].len - (lv_wcount_v2_6 * 4));  if (in_tdc__bytes_req == lv_bytes_xfer_v1_7) { s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_residual_v1_8 = (in_tdc__bytes_req - (lv_bytes_xfer_v1_7 % in_tdc__bytes_req));  s.ret ^= (((lv_residual_v1_8)) ^ in_ret); }
  return s;
}
