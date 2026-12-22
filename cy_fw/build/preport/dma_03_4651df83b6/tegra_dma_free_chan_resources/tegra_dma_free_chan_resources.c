#include <stdint.h>
#define DMA_TRANS_NONE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dc;
  int64_t dc__id;
  int64_t dc__irq;
  int64_t dc__vc;
  int64_t dc__config_init;
  int64_t dc__slave_id;
  int64_t dc__sid_dir;
} St_tegra_dma_free_chan_resources;
St_tegra_dma_free_chan_resources tegra_dma_free_chan_resources(St_tegra_dma_free_chan_resources s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dc, int64_t in_dc__id, int64_t in_dc__irq, int64_t in_dc__vc, int64_t in_dc__config_init, int64_t in_dc__slave_id, int64_t in_dc__sid_dir) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.dc__config_init ^= (((0)) ^ in_dc__config_init); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.dc__slave_id ^= (((-1)) ^ in_dc__slave_id); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.dc__sid_dir ^= (((DMA_TRANS_NONE)) ^ in_dc__sid_dir); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
