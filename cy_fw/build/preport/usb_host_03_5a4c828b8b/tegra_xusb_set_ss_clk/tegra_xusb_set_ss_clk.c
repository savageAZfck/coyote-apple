#include <stdint.h>
#define EINVAL 0
#define TEGRA_XHCI_SS_HIGH_SPEED 0
#define TEGRA_XHCI_SS_LOW_SPEED 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tegra;
  int64_t tegra__pll_u_480m;
  int64_t tegra__clk_m;
  int64_t tegra__dev;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
  int64_t ext_ret_6;
  int64_t ext_ret_7;
  int64_t ext_ret_8;
  int64_t ext_ret_9;
} St_tegra_xusb_set_ss_clk;
St_tegra_xusb_set_ss_clk tegra_xusb_set_ss_clk(St_tegra_xusb_set_ss_clk s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tegra, int64_t in_tegra__pll_u_480m, int64_t in_tegra__clk_m, int64_t in_tegra__dev, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5, int64_t in_ext_ret_6, int64_t in_ext_ret_7, int64_t in_ext_ret_8, int64_t in_ext_ret_9, int64_t rate) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_new_parent_rate_v0_0 = 0; int64_t lv_old_parent_rate_v0_1 = 0;  ;int64_t lv_div_v0_2 = 0; int64_t lv_err_v0_3 = 0;  if (in_ext_ret_0 == rate) { s.ret ^= (((0)) ^ in_ret); } else { if (((rate) == (TEGRA_XHCI_SS_HIGH_SPEED))) {int64_t lv_old_parent_rate_v1_4 = (in_ext_ret_2); int64_t lv_new_parent_rate_v1_5 = (in_ext_ret_3); int64_t lv_div_v1_6 = (lv_new_parent_rate_v1_5 / rate); int64_t lv_err_v1_7 = (in_ext_ret_4);  if (lv_err_v1_7) { s.ret ^= (((lv_err_v1_7)) ^ in_ret); } else {int64_t lv_err_v2_8 = (in_ext_ret_5);  if (lv_err_v2_8) { s.ret ^= (((lv_err_v2_8)) ^ in_ret); } else {int64_t lv_err_v3_9 = (in_ext_ret_6);  if (lv_err_v3_9) { s.ret ^= (((lv_err_v3_9)) ^ in_ret); } else { if (in_ext_ret_9 != rate) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } } } else { if (((rate) == (TEGRA_XHCI_SS_LOW_SPEED))) {int64_t lv_err_v4_10 = (in_ext_ret_7);  if (lv_err_v4_10) { s.ret ^= (((lv_err_v4_10)) ^ in_ret); } else {int64_t lv_err_v5_11 = (in_ext_ret_8);  if (lv_err_v5_11) { s.ret ^= (((lv_err_v5_11)) ^ in_ret); } else { if (in_ext_ret_9 != rate) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } } }
  return s;
}
