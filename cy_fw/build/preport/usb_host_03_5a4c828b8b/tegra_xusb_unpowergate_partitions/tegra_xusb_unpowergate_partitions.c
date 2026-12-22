#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tegra__use_genpd;
  int64_t tegra__genpd_dev_ss;
  int64_t tegra;
  int64_t tegra__genpd_dev_host;
  int64_t tegra__ss_clk;
  int64_t tegra__ss_rst;
  int64_t tegra__host_clk;
  int64_t tegra__host_rst;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_tegra_xusb_unpowergate_partitions;
St_tegra_xusb_unpowergate_partitions tegra_xusb_unpowergate_partitions(St_tegra_xusb_unpowergate_partitions s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tegra__use_genpd, int64_t in_tegra__genpd_dev_ss, int64_t in_tegra, int64_t in_tegra__genpd_dev_host, int64_t in_tegra__ss_clk, int64_t in_tegra__ss_rst, int64_t in_tegra__host_clk, int64_t in_tegra__host_rst, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_rc_v0_0 = 0;  if (in_tegra__use_genpd) {int64_t lv_rc_v1_1 = (in_ext_ret_0);  if (lv_rc_v1_1 < 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((lv_rc_v1_1)) ^ in_ret); } else {int64_t lv_rc_v2_2 = (in_ext_ret_1);  if (lv_rc_v2_2 < 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((lv_rc_v2_2)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } else {int64_t lv_rc_v3_3 = (in_ext_ret_2);  if (lv_rc_v3_3 < 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((lv_rc_v3_3)) ^ in_ret); } else {int64_t lv_rc_v4_4 = (in_ext_ret_3);  if (lv_rc_v4_4 < 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((lv_rc_v4_4)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } }
  return s;
}
