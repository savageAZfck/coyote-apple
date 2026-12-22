#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tegra__regs;
  int64_t cap_regs__hc_capbase;
  int64_t op_regs__status;
  int64_t tegra__dev;
  int64_t tegra;
  int64_t mmio_in_0;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_tegra_xusb_wait_for_falcon;
St_tegra_xusb_wait_for_falcon tegra_xusb_wait_for_falcon(St_tegra_xusb_wait_for_falcon s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tegra__regs, int64_t in_cap_regs__hc_capbase, int64_t in_op_regs__status, int64_t in_tegra__dev, int64_t in_tegra, int64_t in_mmio_in_0, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; int64_t ret;int64_t lv_value_v0_0 = 0;  cap_regs = in_tegra__regs; op_regs = in_tegra__regs + in_ext_ret_0; ret = in_ext_ret_1; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((ret)) ^ in_ret);
  return s;
}
