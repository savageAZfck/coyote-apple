#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "tegra_dma_sid_free.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "tegra_dma_sid_free") == 0 && n == 18) {
      St_tegra_dma_sid_free s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.tdc__slave_id = a[5];
      s.tdc__sid_dir = a[6];
      s.tdc__sid_m2d_reserved = a[7];
      s.tdc__sid_d2m_reserved = a[8];
      St_tegra_dma_sid_free r = tegra_dma_sid_free(s, a[9], a[10], a[11], a[12], a[13], a[14], a[15], a[16], a[17]);
      printf("ok 9"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.tdc__slave_id); printf(" %lld", (long long)r.tdc__sid_dir); printf(" %lld", (long long)r.tdc__sid_m2d_reserved); printf(" %lld", (long long)r.tdc__sid_d2m_reserved); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
