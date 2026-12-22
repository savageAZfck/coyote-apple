#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t vub300__inactivity_timer;
  int64_t vub300__irqpoll_complete;
  int64_t vub300;
  int64_t vub300__usb_transport_fail;
  int64_t vub300__usb_timed_out;
  int64_t vub300__command_out_urb;
  int64_t vub300__command_res_urb;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St___do_poll;
St___do_poll __do_poll(St___do_poll s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_vub300__inactivity_timer, int64_t in_vub300__irqpoll_complete, int64_t in_vub300, int64_t in_vub300__usb_transport_fail, int64_t in_vub300__usb_timed_out, int64_t in_vub300__command_out_urb, int64_t in_vub300__command_res_urb, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_commretval_v0_0 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_commretval_v1_1 = (in_ext_ret_1);  if (in_vub300__usb_transport_fail) { s.ret ^= (((in_ret)) ^ in_ret); } else { if (lv_commretval_v1_1 == 0) { s.vub300__usb_timed_out ^= (((1)) ^ in_vub300__usb_timed_out); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } }
  return s;
}
