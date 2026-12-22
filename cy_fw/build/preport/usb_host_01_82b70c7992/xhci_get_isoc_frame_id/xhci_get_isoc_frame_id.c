#include <stdint.h>
#define EINVAL 0
#define USB_SPEED_FULL 0
#define USB_SPEED_LOW 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t urb__dev__speed;
  int64_t urb__start_frame;
  int64_t urb__interval;
  int64_t xhci;
  int64_t xhci__run_regs__microframe_index;
  int64_t ext_ret_0;
  int64_t mmio_in_0;
  int64_t ext_ret_1;
} St_xhci_get_isoc_frame_id;
St_xhci_get_isoc_frame_id xhci_get_isoc_frame_id(St_xhci_get_isoc_frame_id s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_urb__dev__speed, int64_t in_urb__start_frame, int64_t in_urb__interval, int64_t in_xhci, int64_t in_xhci__run_regs__microframe_index, int64_t in_ext_ret_0, int64_t in_mmio_in_0, int64_t in_ext_ret_1, int64_t index) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_start_frame_v0_0, lv_ist_v0_1, ret = 0;int64_t lv_start_frame_id_v0_2 = 0; int64_t lv_end_frame_id_v0_3 = 0; int64_t lv_current_frame_id_v0_4 = 0;  if (in_urb__dev__speed == USB_SPEED_LOW ||
			in_urb__dev__speed == USB_SPEED_FULL) {int64_t lv_start_frame_v1_5 = (in_urb__start_frame + index * in_urb__interval);   } else {int64_t lv_start_frame_v2_6 = ((in_urb__start_frame + index * in_urb__interval) >> 3);   }int64_t lv_ist_v1_7 = (in_ext_ret_0); int64_t lv_current_frame_id_v1_8 = (in_mmio_in_0); int64_t lv_start_frame_id_v1_9 = ((8)); int64_t lv_end_frame_id_v1_10 = (in_ext_ret_1); int64_t lv_start_frame_v3_11 = ((lv_start_frame_v2_6) & (0x7ff)); int64_t lv_start_frame_id_v2_12 = ((lv_start_frame_id_v1_9 >> 3) & 0x7ff); int64_t lv_end_frame_id_v2_13 = ((lv_end_frame_id_v1_10 >> 3) & 0x7ff);  if (lv_start_frame_id_v2_12 < lv_end_frame_id_v2_13) { if (lv_start_frame_v3_11 > lv_end_frame_id_v2_13 ||
				lv_start_frame_v3_11 < lv_start_frame_id_v2_12) { ret = -EINVAL;  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { if (lv_start_frame_id_v2_12 > lv_end_frame_id_v2_13) { if ((lv_start_frame_v3_11 > lv_end_frame_id_v2_13 &&
				lv_start_frame_v3_11 < lv_start_frame_id_v2_12)) { ret = -EINVAL;  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { ret = -EINVAL;  } } if (index == 0) { if (ret == -EINVAL || lv_start_frame_v3_11 == lv_start_frame_id_v2_12) {int64_t lv_start_frame_v4_14 = (lv_start_frame_id_v2_12 + 1);  if (in_urb__dev__speed == USB_SPEED_LOW ||
					in_urb__dev__speed == USB_SPEED_FULL) { s.urb__start_frame ^= (((lv_start_frame_v4_14)) ^ in_urb__start_frame);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else
				s.urb__start_frame ^= (((lv_start_frame_v4_14 << 3)) ^ in_urb__start_frame); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); ret = 0;  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret); } if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } else { s.ret ^= (((lv_start_frame_v4_14)) ^ in_ret); }
  return s;
}
