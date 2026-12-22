#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t vub300__udev;
  int64_t vub300__system_port_status;
  int64_t vub300;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_check_vub300_port_status;
St_check_vub300_port_status check_vub300_port_status(St_check_vub300_port_status s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_vub300__udev, int64_t in_vub300__system_port_status, int64_t in_vub300, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_retval_v0_0 = 0; int64_t lv_retval_v1_1 = (in_ext_ret_1);  if (sizeof(in_vub300__system_port_status) == lv_retval_v1_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
