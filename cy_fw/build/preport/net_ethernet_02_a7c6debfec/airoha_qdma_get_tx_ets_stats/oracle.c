#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "airoha_qdma_get_tx_ets_stats.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "airoha_qdma_get_tx_ets_stats") == 0 && n == 27) {
      St_airoha_qdma_get_tx_ets_stats s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.netdev = a[5];
      s.netdev__cpu_tx_packets = a[6];
      s.netdev__fwd_tx_packets = a[7];
      s.opt__stats = a[8];
      s.ext_ret_0 = a[9];
      s.ext_ret_1 = a[10];
      s.ext_ret_2 = a[11];
      s.ext_ret_3 = a[12];
      St_airoha_qdma_get_tx_ets_stats r = airoha_qdma_get_tx_ets_stats(s, a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26]);
      printf("ok 13"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.netdev); printf(" %lld", (long long)r.netdev__cpu_tx_packets); printf(" %lld", (long long)r.netdev__fwd_tx_packets); printf(" %lld", (long long)r.opt__stats); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf(" %lld", (long long)r.ext_ret_3); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
