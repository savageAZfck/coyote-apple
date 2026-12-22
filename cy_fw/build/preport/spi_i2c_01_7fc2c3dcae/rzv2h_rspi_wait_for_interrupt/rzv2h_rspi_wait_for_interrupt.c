#include <stdint.h>
#define ETIMEDOUT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t rspi__wait;
  int64_t rspi__status;
  int64_t ext_ret_0;
} St_rzv2h_rspi_wait_for_interrupt;
St_rzv2h_rspi_wait_for_interrupt rzv2h_rspi_wait_for_interrupt(St_rzv2h_rspi_wait_for_interrupt s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_rspi__wait, int64_t in_rspi__status, int64_t in_ext_ret_0, int64_t wait_mask) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.ret ^= (((in_ext_ret_0 == 0 ? -ETIMEDOUT : 0)) ^ in_ret);
  return s;
}
