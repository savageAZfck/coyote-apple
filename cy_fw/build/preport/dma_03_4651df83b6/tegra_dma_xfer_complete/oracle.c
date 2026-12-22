#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "tegra_dma_xfer_complete.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "tegra_dma_xfer_complete") == 0 && n == 18) {
      St_tegra_dma_xfer_complete s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.tdc__dma_desc__vd = a[5];
      s.tdc = a[6];
      s.tdc__dma_desc = a[7];
      s.tdc__status = a[8];
      St_tegra_dma_xfer_complete r = tegra_dma_xfer_complete(s, a[9], a[10], a[11], a[12], a[13], a[14], a[15], a[16], a[17]);
      printf("ok 9"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.tdc__dma_desc__vd); printf(" %lld", (long long)r.tdc); printf(" %lld", (long long)r.tdc__dma_desc); printf(" %lld", (long long)r.tdc__status); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
