#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t t__usb_timed_out;
  int64_t t__sg_request;
  int64_t t__command_out_urb;
  int64_t t__command_res_urb;
} St_vub300_sg_timed_out;
St_vub300_sg_timed_out vub300_sg_timed_out(St_vub300_sg_timed_out s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_t__usb_timed_out, int64_t in_t__sg_request, int64_t in_t__command_out_urb, int64_t in_t__command_res_urb) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; s.t__usb_timed_out ^= (((1)) ^ in_t__usb_timed_out); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
