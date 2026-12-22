#include <stdint.h>
#define DMA_DEV_TO_MEM 0
#define DMA_MEM_TO_DEV 0
#define EINVAL 0
#define TEGRA_GPCDMA_CSR_DMA_IO2MEM_FC 0
#define TEGRA_GPCDMA_CSR_DMA_MEM2IO_FC 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t apb_addr;
  int64_t tdc__dma_sconfig;
  int64_t mmio_seq;
  int64_t tdc;
  int64_t burst_size;
  int64_t slave_bw;
  int64_t csr;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_get_transfer_param;
St_get_transfer_param get_transfer_param(St_get_transfer_param s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_apb_addr, int64_t in_tdc__dma_sconfig, int64_t in_mmio_seq, int64_t in_tdc, int64_t in_burst_size, int64_t in_slave_bw, int64_t in_csr, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t direction) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (((direction) == (DMA_MEM_TO_DEV))) { *s.apb_addr ^= (((in_tdc__dma_sconfig.dst_addr)) ^ in_apb_addr); *s.mmio_seq ^= (((in_ext_ret_0)) ^ in_mmio_seq); *s.burst_size ^= (((in_tdc__dma_sconfig.dst_maxburst)) ^ in_burst_size); *s.slave_bw ^= (((in_tdc__dma_sconfig.dst_addr_width)) ^ in_slave_bw); *s.csr ^= (((TEGRA_GPCDMA_CSR_DMA_MEM2IO_FC)) ^ in_csr); s.ret ^= (((0)) ^ in_ret); } else { if (((direction) == (DMA_DEV_TO_MEM))) { *s.apb_addr ^= (((in_tdc__dma_sconfig.src_addr)) ^ in_apb_addr); *s.mmio_seq ^= (((in_ext_ret_2)) ^ in_mmio_seq); *s.burst_size ^= (((in_tdc__dma_sconfig.src_maxburst)) ^ in_burst_size); *s.slave_bw ^= (((in_tdc__dma_sconfig.src_addr_width)) ^ in_slave_bw); *s.csr ^= (((TEGRA_GPCDMA_CSR_DMA_IO2MEM_FC)) ^ in_csr); s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  s.ret ^= (((-EINVAL)) ^ in_ret); } }
  return s;
}
