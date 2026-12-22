#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t kref;
  int64_t vub300__command_out_urb;
  int64_t vub300__command_res_urb;
  int64_t vub300__udev;
  int64_t ext_ret_0;
} St_vub300_delete;
St_vub300_delete vub300_delete(St_vub300_delete s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_kref, int64_t in_vub300__command_out_urb, int64_t in_vub300__command_res_urb, int64_t in_vub300__udev, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

struct vub300_mmc_host *vub300 = in_ext_ret_0; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.vub300__command_out_urb ^= (((0)) ^ in_vub300__command_out_urb); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.vub300__command_res_urb ^= (((0)) ^ in_vub300__command_res_urb); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
