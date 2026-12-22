#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "is_host_mode_phy.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "is_host_mode_phy") == 0 && n == 32) {
      St_is_host_mode_phy s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.tegra__soc__phy_types = a[5];
      s.tegra = a[6];
      s.tegra__otg_usb2_port = a[7];
      s.tegra__host_mode = a[8];
      s.tegra__otg_usb3_port = a[9];
      s.ext_ret_0 = a[10];
      s.ext_ret_1 = a[11];
      s.ext_ret_2 = a[12];
      s.ext_ret_3 = a[13];
      s.ext_ret_4 = a[14];
      St_is_host_mode_phy r = is_host_mode_phy(s, a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31]);
      printf("ok 15"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.tegra__soc__phy_types); printf(" %lld", (long long)r.tegra); printf(" %lld", (long long)r.tegra__otg_usb2_port); printf(" %lld", (long long)r.tegra__host_mode); printf(" %lld", (long long)r.tegra__otg_usb3_port); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf(" %lld", (long long)r.ext_ret_3); printf(" %lld", (long long)r.ext_ret_4); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
