#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t channel__ch_base;
  int64_t channel__ch_cmn_base;
  int64_t mmio_in_0;
  int64_t mmio_in_1;
} St_rz_dmac_ch_readl;
St_rz_dmac_ch_readl rz_dmac_ch_readl(St_rz_dmac_ch_readl s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_channel__ch_base, int64_t in_channel__ch_cmn_base, int64_t in_mmio_in_0, int64_t in_mmio_in_1, int64_t offset, int64_t which) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (which) { s.ret ^= (((in_mmio_in_0)) ^ in_ret); } else { s.ret ^= (((in_mmio_in_1)) ^ in_ret); }
  return s;
}
