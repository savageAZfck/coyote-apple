#include <stdint.h>
#define TEGRA_GPCDMA_CSR_REQ_SEL_MASK 0
#define TEGRA_GPCDMA_CSR_REQ_SEL_UNUSED 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tdc;
  int64_t tdc__regs__csr;
  int64_t tdc__tdma__base_addr;
  int64_t tdc__chan_base_offset;
  int64_t tdc__regs__status;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_tegra_dma_stop_client;
St_tegra_dma_stop_client tegra_dma_stop_client(St_tegra_dma_stop_client s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tdc, int64_t in_tdc__regs__csr, int64_t in_tdc__tdma__base_addr, int64_t in_tdc__chan_base_offset, int64_t in_tdc__regs__status, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t ret;int64_t lv_status_v0_0 = 0; int64_t lv_csr_v0_1 = 0; int64_t lv_csr_v1_2 = (in_ext_ret_0); int64_t lv_csr_v2_3 = ((lv_csr_v1_2) & (~(TEGRA_GPCDMA_CSR_REQ_SEL_MASK))); int64_t lv_csr_v3_4 = ((lv_csr_v2_3) | (TEGRA_GPCDMA_CSR_REQ_SEL_UNUSED));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); ret = in_ext_ret_1; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((ret)) ^ in_ret);
  return s;
}
