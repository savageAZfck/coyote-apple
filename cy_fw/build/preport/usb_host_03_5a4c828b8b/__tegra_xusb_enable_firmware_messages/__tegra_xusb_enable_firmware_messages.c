#include <stdint.h>
#define MBOX_CMD_MSG_ENABLED 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tegra;
  int64_t tegra__dev;
  int64_t ext_ret_0;
} St___tegra_xusb_enable_firmware_messages;
St___tegra_xusb_enable_firmware_messages __tegra_xusb_enable_firmware_messages(St___tegra_xusb_enable_firmware_messages s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tegra, int64_t in_tegra__dev, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

struct tegra_xusb_mbox_msg msg;int64_t lv_err_v0_0 = 0;  msg.cmd = MBOX_CMD_MSG_ENABLED; msg.data = 0;int64_t lv_err_v1_1 = (in_ext_ret_0);  if (lv_err_v1_1 < 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((lv_err_v1_1)) ^ in_ret);
  return s;
}
