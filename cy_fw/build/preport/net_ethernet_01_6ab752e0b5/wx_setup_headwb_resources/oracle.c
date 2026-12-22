#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "wx_setup_headwb_resources.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "wx_setup_headwb_resources") == 0 && n == 24) {
      St_wx_setup_headwb_resources s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.tx_ring__flags = a[5];
      s.tx_ring__q_vector = a[6];
      s.tx_ring__headwb_mem = a[7];
      s.tx_ring__dev = a[8];
      s.tx_ring__headwb_dma = a[9];
      s.ext_ret_0 = a[10];
      s.dma_live_0 = a[11];
      St_wx_setup_headwb_resources r = wx_setup_headwb_resources(s, a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23]);
      printf("ok 12"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.tx_ring__flags); printf(" %lld", (long long)r.tx_ring__q_vector); printf(" %lld", (long long)r.tx_ring__headwb_mem); printf(" %lld", (long long)r.tx_ring__dev); printf(" %lld", (long long)r.tx_ring__headwb_dma); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.dma_live_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
