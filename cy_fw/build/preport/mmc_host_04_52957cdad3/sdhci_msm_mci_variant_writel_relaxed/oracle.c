#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sdhci_msm_mci_variant_writel_relaxed.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "sdhci_msm_mci_variant_writel_relaxed") == 0 && n == 14) {
      St_sdhci_msm_mci_variant_writel_relaxed s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.host__core_mem = a[5];
      St_sdhci_msm_mci_variant_writel_relaxed r = sdhci_msm_mci_variant_writel_relaxed(s, a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13]);
      printf("ok 6"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.host__core_mem); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
