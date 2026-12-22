#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dc__irq;
  int64_t dc__name;
  int64_t dc;
  int64_t dc__vc;
  int64_t dc__config_init;
  int64_t ext_ret_0;
} St_tegra_dma_alloc_chan_resources;
St_tegra_dma_alloc_chan_resources tegra_dma_alloc_chan_resources(St_tegra_dma_alloc_chan_resources s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dc__irq, int64_t in_dc__name, int64_t in_dc, int64_t in_dc__vc, int64_t in_dc__config_init, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; int64_t ret; ret = in_ext_ret_0; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.dc__config_init ^= (((0)) ^ in_dc__config_init); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); }
  return s;
}
