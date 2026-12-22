#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tegra__genpd_dev_host;
  int64_t dev;
  int64_t tegra__genpd_dev_ss;
  int64_t tegra__use_genpd;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_tegra_xusb_powerdomain_init;
St_tegra_xusb_powerdomain_init tegra_xusb_powerdomain_init(St_tegra_xusb_powerdomain_init s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tegra__genpd_dev_host, int64_t in_dev, int64_t in_tegra__genpd_dev_ss, int64_t in_tegra__use_genpd, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_err_v0_0 = 0;  s.tegra__genpd_dev_host ^= (((in_ext_ret_0)) ^ in_tegra__genpd_dev_host); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (((in_tegra__genpd_dev_host) < 0)) {int64_t lv_err_v1_1 = ((in_tegra__genpd_dev_host));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((lv_err_v1_1)) ^ in_ret); } else { s.tegra__genpd_dev_ss ^= (((in_ext_ret_1)) ^ in_tegra__genpd_dev_ss); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (((in_tegra__genpd_dev_ss) < 0)) {int64_t lv_err_v2_2 = ((in_tegra__genpd_dev_ss));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((lv_err_v2_2)) ^ in_ret); } else { s.tegra__use_genpd ^= (((1)) ^ in_tegra__use_genpd); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
