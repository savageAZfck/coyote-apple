#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "tegra_dma_free_chan_resources.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "tegra_dma_free_chan_resources") == 0 && n == 24) {
      St_tegra_dma_free_chan_resources s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.dc = a[5];
      s.dc__id = a[6];
      s.dc__irq = a[7];
      s.dc__vc = a[8];
      s.dc__config_init = a[9];
      s.dc__slave_id = a[10];
      s.dc__sid_dir = a[11];
      St_tegra_dma_free_chan_resources r = tegra_dma_free_chan_resources(s, a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23]);
      printf("ok 12"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.dc); printf(" %lld", (long long)r.dc__id); printf(" %lld", (long long)r.dc__irq); printf(" %lld", (long long)r.dc__vc); printf(" %lld", (long long)r.dc__config_init); printf(" %lld", (long long)r.dc__slave_id); printf(" %lld", (long long)r.dc__sid_dir); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
