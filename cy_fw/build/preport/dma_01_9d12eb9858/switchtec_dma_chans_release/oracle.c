#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "switchtec_dma_chans_release.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "switchtec_dma_chans_release") == 0 && n == 16) {
      St_switchtec_dma_chans_release s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.swdma_dev__chan_cnt = a[5];
      s.pdev = a[6];
      s.swdma_dev__swdma_chans = a[7];
      St_switchtec_dma_chans_release r = switchtec_dma_chans_release(s, a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15]);
      printf("ok 8"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.swdma_dev__chan_cnt); printf(" %lld", (long long)r.pdev); printf(" %lld", (long long)r.swdma_dev__swdma_chans); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
