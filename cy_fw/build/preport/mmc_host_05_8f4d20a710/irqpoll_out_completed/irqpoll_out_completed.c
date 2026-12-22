#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t urb__context;
  int64_t urb__status;
  int64_t vub300__usb_transport_fail;
  int64_t vub300__irqpoll_complete;
  int64_t vub300__udev;
  int64_t vub300__cmnd_res_ep;
  int64_t vub300__command_res_urb;
  int64_t vub300__resp;
  int64_t vub300__command_res_urb__actual_length;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_irqpoll_out_completed;
St_irqpoll_out_completed irqpoll_out_completed(St_irqpoll_out_completed s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_urb__context, int64_t in_urb__status, int64_t in_vub300__usb_transport_fail, int64_t in_vub300__irqpoll_complete, int64_t in_vub300__udev, int64_t in_vub300__cmnd_res_ep, int64_t in_vub300__command_res_urb, int64_t in_vub300__resp, int64_t in_vub300__command_res_urb__actual_length, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

struct vub300_mmc_host *vub300 = (struct vub300_mmc_host *)in_urb__context; if (in_urb__status) { s.vub300__usb_transport_fail ^= (((in_urb__status)) ^ in_vub300__usb_transport_fail); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { int64_t ret;int64_t lv_pipe_v0_0 = in_ext_ret_0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.vub300__command_res_urb__actual_length ^= (((0)) ^ in_vub300__command_res_urb__actual_length); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); ret = in_ext_ret_1; if (ret) { s.vub300__usb_transport_fail ^= (((ret)) ^ in_vub300__usb_transport_fail); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((0)) ^ in_ret); }
  return s;
}
