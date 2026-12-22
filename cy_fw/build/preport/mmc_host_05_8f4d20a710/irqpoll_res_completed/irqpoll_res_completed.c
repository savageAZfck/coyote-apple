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
} St_irqpoll_res_completed;
St_irqpoll_res_completed irqpoll_res_completed(St_irqpoll_res_completed s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_urb__context, int64_t in_urb__status, int64_t in_vub300__usb_transport_fail, int64_t in_vub300__irqpoll_complete) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

struct vub300_mmc_host *vub300 = (struct vub300_mmc_host *)in_urb__context; if (in_urb__status) { s.vub300__usb_transport_fail ^= (((in_urb__status)) ^ in_vub300__usb_transport_fail);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
