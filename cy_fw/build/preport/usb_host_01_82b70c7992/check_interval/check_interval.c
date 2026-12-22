#include <stdint.h>
#define USB_SPEED_FULL 0
#define USB_SPEED_LOW 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ep_ctx__ep_info;
  int64_t urb__interval;
  int64_t urb__dev__speed;
  int64_t urb__dev__dev;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_check_interval;
St_check_interval check_interval(St_check_interval s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ep_ctx__ep_info, int64_t in_urb__interval, int64_t in_urb__dev__speed, int64_t in_urb__dev__dev, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_xhci_interval_v0_0 = 0; int64_t lv_ep_interval_v0_1 = 0; int64_t lv_xhci_interval_v1_2 = (in_ext_ret_0); int64_t lv_ep_interval_v1_3 = (in_urb__interval);  if (in_urb__dev__speed == USB_SPEED_LOW ||
			in_urb__dev__speed == USB_SPEED_FULL) {int64_t lv_ep_interval_v2_4 = ((lv_ep_interval_v1_3) * (8));   } else { s.ret ^= (((in_ret)) ^ in_ret); } if (lv_xhci_interval_v1_2 != lv_ep_interval_v2_4) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.urb__interval ^= (((lv_xhci_interval_v1_2)) ^ in_urb__interval); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_urb__dev__speed == USB_SPEED_LOW ||
				in_urb__dev__speed == USB_SPEED_FULL) { s.urb__interval ^= ((((in_urb__interval) / (8))) ^ in_urb__interval);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
