#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sdhci_msm_remove.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "sdhci_msm_remove") == 0 && n == 24) {
      St_sdhci_msm_remove s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.pdev__ioaddr = a[5];
      s.pdev = a[6];
      s.pdev__dev = a[7];
      s.pdev__bulk_clks = a[8];
      s.pdev__bus_clk = a[9];
      s.ext_ret_0 = a[10];
      s.ext_ret_1 = a[11];
      St_sdhci_msm_remove r = sdhci_msm_remove(s, a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23]);
      printf("ok 12"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.pdev__ioaddr); printf(" %lld", (long long)r.pdev); printf(" %lld", (long long)r.pdev__dev); printf(" %lld", (long long)r.pdev__bulk_clks); printf(" %lld", (long long)r.pdev__bus_clk); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
