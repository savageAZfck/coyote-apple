#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "rz_dmac_terminate_all.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "rz_dmac_terminate_all") == 0 && n == 22) {
      St_rz_dmac_terminate_all s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.chan__vc = a[5];
      s.chan = a[6];
      s.chan__lmdesc = a[7];
      s.chan__ld_active = a[8];
      s.chan__ld_free = a[9];
      s.chan__ld_queue = a[10];
      St_rz_dmac_terminate_all r = rz_dmac_terminate_all(s, a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21]);
      printf("ok 11"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.chan__vc); printf(" %lld", (long long)r.chan); printf(" %lld", (long long)r.chan__lmdesc); printf(" %lld", (long long)r.chan__ld_active); printf(" %lld", (long long)r.chan__ld_free); printf(" %lld", (long long)r.chan__ld_queue); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
