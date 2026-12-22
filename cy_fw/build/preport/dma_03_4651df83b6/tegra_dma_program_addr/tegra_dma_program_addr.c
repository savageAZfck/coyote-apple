#include <stdint.h>
#define TEGRA_GPCDMA_HIGH_ADDR_DST_PTR 0
#define TEGRA_GPCDMA_HIGH_ADDR_SRC_PTR 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tdc;
  int64_t tdc__regs__src;
  int64_t sg_req__src;
  int64_t tdc__regs__dst;
  int64_t sg_req__dst;
  int64_t tdc__tdma__chip_data__addr_bits;
  int64_t tdc__regs__src_high;
  int64_t tdc__regs__dst_high;
  int64_t tdc__regs__high_addr;
} St_tegra_dma_program_addr;
St_tegra_dma_program_addr tegra_dma_program_addr(St_tegra_dma_program_addr s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tdc, int64_t in_tdc__regs__src, int64_t in_sg_req__src, int64_t in_tdc__regs__dst, int64_t in_sg_req__dst, int64_t in_tdc__tdma__chip_data__addr_bits, int64_t in_tdc__regs__src_high, int64_t in_tdc__regs__dst_high, int64_t in_tdc__regs__high_addr) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_tdc__tdma__chip_data__addr_bits > 39) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else {int64_t lv_src_high_v0_0 = ((((in_sg_req__src) >> 32)) & (TEGRA_GPCDMA_HIGH_ADDR_SRC_PTR) ); int64_t lv_dst_high_v0_1 = ((((in_sg_req__dst) >> 32)) & (TEGRA_GPCDMA_HIGH_ADDR_DST_PTR) );  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
