#include <stdint.h>
#define DMA_DEV_TO_MEM 0
#define DMA_MEM_TO_DEV 0
#define EINVAL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tdc__slave_id;
  int64_t tdc__sid_m2d_reserved;
  int64_t tdc__dev;
  int64_t tdc__sid_d2m_reserved;
  int64_t tdc__sid_dir;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_tegra_dma_sid_reserve;
St_tegra_dma_sid_reserve tegra_dma_sid_reserve(St_tegra_dma_sid_reserve s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tdc__slave_id, int64_t in_tdc__sid_m2d_reserved, int64_t in_tdc__dev, int64_t in_tdc__sid_d2m_reserved, int64_t in_tdc__sid_dir, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t direction) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_sid_v0_0 = in_tdc__slave_id;  if (!in_ext_ret_0) { s.ret ^= (((0)) ^ in_ret); } else { if (((direction) == (DMA_MEM_TO_DEV))) { if (in_ext_ret_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.tdc__sid_dir ^= (((direction)) ^ in_tdc__sid_dir); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } } else { if (((direction) == (DMA_DEV_TO_MEM))) { if (in_ext_ret_2) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.tdc__sid_dir ^= (((direction)) ^ in_tdc__sid_dir); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret);  s.tdc__sid_dir ^= (((direction)) ^ in_tdc__sid_dir); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } } }
  return s;
}
