#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t vub300__cmnd;
  int64_t vub300__command_out_urb;
  int64_t vub300__udev;
  int64_t vub300__cmnd_out_ep;
  int64_t vub300;
  int64_t vub300__usb_transport_fail;
  int64_t vub300__irqpoll_complete;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_send_irqpoll;
St_send_irqpoll send_irqpoll(St_send_irqpoll s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_vub300__cmnd, int64_t in_vub300__command_out_urb, int64_t in_vub300__udev, int64_t in_vub300__cmnd_out_ep, int64_t in_vub300, int64_t in_vub300__usb_transport_fail, int64_t in_vub300__irqpoll_complete, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_retval_v0_0 = 0; int64_t lv_timeout_v0_1 = 0xFFFF & (0x0001FFFF - firmware_irqpoll_timeout);  in_vub300__cmnd.poll.header_size = 22; in_vub300__cmnd.poll.header_type = 1; in_vub300__cmnd.poll.port_number = 0; in_vub300__cmnd.poll.command_type = 2; in_vub300__cmnd.poll.poll_timeout_lsb = 0xFF & (int64_t)lv_timeout_v0_1; in_vub300__cmnd.poll.poll_timeout_msb = 0xFF & (int64_t)(lv_timeout_v0_1 >> 8); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_retval_v1_2 = (in_ext_ret_1);  if (0 > lv_retval_v1_2) { s.vub300__usb_transport_fail ^= (((lv_retval_v1_2)) ^ in_vub300__usb_transport_fail); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); }
  return s;
}
