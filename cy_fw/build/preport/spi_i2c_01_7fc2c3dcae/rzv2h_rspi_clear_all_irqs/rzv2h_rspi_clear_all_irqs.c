#include <stdint.h>
#define RSPI_SPSRC_CLEAR 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t rspi__base;
  int64_t rspi__status;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
} St_rzv2h_rspi_clear_all_irqs;
St_rzv2h_rspi_clear_all_irqs rzv2h_rspi_clear_all_irqs(St_rzv2h_rspi_clear_all_irqs s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_rspi__base, int64_t in_rspi__status, int64_t in_mmio_out_0, int64_t in_mmio_addr_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.mmio_out_0 ^= (((RSPI_SPSRC_CLEAR)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.rspi__status ^= (((0)) ^ in_rspi__status); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); 
  return s;
}
