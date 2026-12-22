#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "switchtec_dma_chan_free.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "switchtec_dma_chan_free") == 0 && n == 26) {
      St_switchtec_dma_chan_free s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.swdma_chan__submit_lock = a[5];
      s.swdma_chan__ring_active = a[6];
      s.swdma_chan__complete_lock = a[7];
      s.swdma_chan__comp_ring_active = a[8];
      s.pdev = a[9];
      s.swdma_chan__irq = a[10];
      s.swdma_chan = a[11];
      s.swdma_chan__desc_task = a[12];
      St_switchtec_dma_chan_free r = switchtec_dma_chan_free(s, a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25]);
      printf("ok 13"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.swdma_chan__submit_lock); printf(" %lld", (long long)r.swdma_chan__ring_active); printf(" %lld", (long long)r.swdma_chan__complete_lock); printf(" %lld", (long long)r.swdma_chan__comp_ring_active); printf(" %lld", (long long)r.pdev); printf(" %lld", (long long)r.swdma_chan__irq); printf(" %lld", (long long)r.swdma_chan); printf(" %lld", (long long)r.swdma_chan__desc_task); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
