#include <stdint.h>
#define MMCCLK_CLKEN 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host;
  int64_t host__base;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
  int64_t mmio_out_2;
  int64_t mmio_addr_2;
  int64_t mmio_out_3;
  int64_t mmio_addr_3;
} St_init_mmcsd_host;
St_init_mmcsd_host init_mmcsd_host(St_init_mmcsd_host s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host, int64_t in_host__base, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_out_1, int64_t in_mmio_addr_1, int64_t in_mmio_out_2, int64_t in_mmio_addr_2, int64_t in_mmio_out_3, int64_t in_mmio_addr_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.mmio_out_0 ^= (((0)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmio_out_1 ^= (((MMCCLK_CLKEN)) ^ in_mmio_out_1); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmio_out_2 ^= (((0x1FFF)) ^ in_mmio_out_2); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmio_out_3 ^= (((0xFFFF)) ^ in_mmio_out_3); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
