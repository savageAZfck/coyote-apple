#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "tegra_xusb_clk_disable.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "tegra_xusb_clk_disable") == 0 && n == 22) {
      St_tegra_xusb_clk_disable s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.tegra__pll_e = a[5];
      s.tegra__host_clk = a[6];
      s.tegra__ss_clk = a[7];
      s.tegra__falcon_clk = a[8];
      s.tegra__fs_src_clk = a[9];
      s.tegra__hs_src_clk = a[10];
      St_tegra_xusb_clk_disable r = tegra_xusb_clk_disable(s, a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21]);
      printf("ok 11"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.tegra__pll_e); printf(" %lld", (long long)r.tegra__host_clk); printf(" %lld", (long long)r.tegra__ss_clk); printf(" %lld", (long long)r.tegra__falcon_clk); printf(" %lld", (long long)r.tegra__fs_src_clk); printf(" %lld", (long long)r.tegra__hs_src_clk); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
