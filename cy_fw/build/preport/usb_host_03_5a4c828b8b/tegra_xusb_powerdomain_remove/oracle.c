#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "tegra_xusb_powerdomain_remove.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "tegra_xusb_powerdomain_remove") == 0 && n == 20) {
      St_tegra_xusb_powerdomain_remove s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.tegra__use_genpd = a[5];
      s.tegra__genpd_dev_ss = a[6];
      s.tegra__genpd_dev_host = a[7];
      s.ext_ret_0 = a[8];
      s.ext_ret_1 = a[9];
      St_tegra_xusb_powerdomain_remove r = tegra_xusb_powerdomain_remove(s, a[10], a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19]);
      printf("ok 10"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.tegra__use_genpd); printf(" %lld", (long long)r.tegra__genpd_dev_ss); printf(" %lld", (long long)r.tegra__genpd_dev_host); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
