#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sdhci_msm_ice_cfg.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "sdhci_msm_ice_cfg") == 0 && n == 20) {
      St_sdhci_msm_ice_cfg s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.mrq__crypto_ctx = a[5];
      s.host__non_cqe_ice_init_done = a[6];
      s.host = a[7];
      s.mrq__crypto_key_slot = a[8];
      s.mrq__crypto_ctx__bc_dun = a[9];
      St_sdhci_msm_ice_cfg r = sdhci_msm_ice_cfg(s, a[10], a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19]);
      printf("ok 10"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.mrq__crypto_ctx); printf(" %lld", (long long)r.host__non_cqe_ice_init_done); printf(" %lld", (long long)r.host); printf(" %lld", (long long)r.mrq__crypto_key_slot); printf(" %lld", (long long)r.mrq__crypto_ctx__bc_dun); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
