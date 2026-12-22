#include <stdint.h>
#define MAX3421_MODE_HUBPRE_BIT 0
#define MAX3421_MODE_LOWSPEED_BIT 0
#define USB_PORT_STAT_LOW_SPEED 0
#define USB_SPEED_LOW 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t hcd__mode;
  int64_t hcd__port_status;
  int64_t dev__speed;
  int64_t hcd;
} St_max3421_set_speed;
St_max3421_set_speed max3421_set_speed(St_max3421_set_speed s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_hcd__mode, int64_t in_hcd__port_status, int64_t in_dev__speed, int64_t in_hcd) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_mode_lowspeed_v0_0 = 0; int64_t lv_mode_hubpre_v0_1 = 0; int64_t lv_mode_v0_2 = in_hcd__mode; int64_t lv_mode_lowspeed_v1_3 = ((1 << (MAX3421_MODE_LOWSPEED_BIT))); int64_t lv_mode_hubpre_v1_4 = ((1 << (MAX3421_MODE_HUBPRE_BIT)));  if (in_hcd__port_status & USB_PORT_STAT_LOW_SPEED) {int64_t lv_mode_v1_5 = ((lv_mode_v0_2) | (lv_mode_lowspeed_v1_3)); int64_t lv_mode_v2_6 = ((lv_mode_v1_5) & (~lv_mode_hubpre_v1_4));   } else { if (in_dev__speed == USB_SPEED_LOW) {int64_t lv_mode_v3_7 = ((lv_mode_v2_6) | (lv_mode_lowspeed_v1_3 | lv_mode_hubpre_v1_4));   } else {int64_t lv_mode_v4_8 = ((lv_mode_v3_7) & (~(lv_mode_lowspeed_v1_3 | lv_mode_hubpre_v1_4)));   } } if (lv_mode_v4_8 != in_hcd__mode) { s.hcd__mode ^= (((lv_mode_v4_8)) ^ in_hcd__mode); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
