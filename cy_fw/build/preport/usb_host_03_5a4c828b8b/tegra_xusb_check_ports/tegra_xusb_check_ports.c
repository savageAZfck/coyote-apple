#include <stdint.h>
#define EBUSY 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tegra__usb2_rhub__bus_state__bus_suspended;
  int64_t tegra__lock;
  int64_t tegra__usb2_rhub;
  int64_t tegra__usb3_rhub;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_tegra_xusb_check_ports;
St_tegra_xusb_check_ports tegra_xusb_check_ports(St_tegra_xusb_check_ports s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tegra__usb2_rhub__bus_state__bus_suspended, int64_t in_tegra__lock, int64_t in_tegra__usb2_rhub, int64_t in_tegra__usb3_rhub, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_flags_v0_0 = 0; int64_t lv_err_v0_1 = 0;  if (in_tegra__usb2_rhub__bus_state__bus_suspended) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (!in_ext_ret_0 ||
	    !in_ext_ret_1) {int64_t lv_err_v1_2 = (-EBUSY);   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((lv_err_v1_2)) ^ in_ret);
  return s;
}
