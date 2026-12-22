#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t channel__ch_base;
  int64_t channel__ch_cmn_base;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
} St_rz_dmac_ch_writel;
St_rz_dmac_ch_writel rz_dmac_ch_writel(St_rz_dmac_ch_writel s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_channel__ch_base, int64_t in_channel__ch_cmn_base, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_out_1, int64_t in_mmio_addr_1, int64_t val, int64_t offset, int64_t which) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (which) { s.mmio_out_0 ^= (((val)) ^ in_mmio_out_0);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); else
		s.mmio_out_1 ^= (((val)) ^ in_mmio_out_1); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); 
  return s;
}
