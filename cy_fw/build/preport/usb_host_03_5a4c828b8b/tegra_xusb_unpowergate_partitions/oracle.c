#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "tegra_xusb_unpowergate_partitions.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "tegra_xusb_unpowergate_partitions") == 0 && n == 34) {
      St_tegra_xusb_unpowergate_partitions s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.tegra__use_genpd = a[5];
      s.tegra__genpd_dev_ss = a[6];
      s.tegra = a[7];
      s.tegra__genpd_dev_host = a[8];
      s.tegra__ss_clk = a[9];
      s.tegra__ss_rst = a[10];
      s.tegra__host_clk = a[11];
      s.tegra__host_rst = a[12];
      s.ext_ret_0 = a[13];
      s.ext_ret_1 = a[14];
      s.ext_ret_2 = a[15];
      s.ext_ret_3 = a[16];
      St_tegra_xusb_unpowergate_partitions r = tegra_xusb_unpowergate_partitions(s, a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32], a[33]);
      printf("ok 17"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.tegra__use_genpd); printf(" %lld", (long long)r.tegra__genpd_dev_ss); printf(" %lld", (long long)r.tegra); printf(" %lld", (long long)r.tegra__genpd_dev_host); printf(" %lld", (long long)r.tegra__ss_clk); printf(" %lld", (long long)r.tegra__ss_rst); printf(" %lld", (long long)r.tegra__host_clk); printf(" %lld", (long long)r.tegra__host_rst); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf(" %lld", (long long)r.ext_ret_3); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
