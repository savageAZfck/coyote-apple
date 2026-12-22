#include <stdint.h>
#define MAX3421_HXFR_SETUP 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t hcd;
  int64_t urb__setup_packet;
} St_max3421_ctrl_setup;
St_max3421_ctrl_setup max3421_ctrl_setup(St_max3421_ctrl_setup s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_hcd, int64_t in_urb__setup_packet) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((MAX3421_HXFR_SETUP)) ^ in_ret);
  return s;
}
