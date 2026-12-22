#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "macsec_set_replay_protection.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "macsec_set_replay_protection") == 0 && n == 16) {
      St_macsec_set_replay_protection s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.attrs__replay_protect = a[5];
      s.attrs__replay_window = a[6];
      s.aso_ctx = a[7];
      St_macsec_set_replay_protection r = macsec_set_replay_protection(s, a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15]);
      printf("ok 8"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.attrs__replay_protect); printf(" %lld", (long long)r.attrs__replay_window); printf(" %lld", (long long)r.aso_ctx); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
