#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "mpc_i2c_finish.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "mpc_i2c_finish") == 0 && n == 21) {
      St_mpc_i2c_finish s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.i2c__rc = a[5];
      s.i2c__block = a[6];
      s.i2c__cntl_bits = a[7];
      s.i2c = a[8];
      s.i2c__waitq = a[9];
      St_mpc_i2c_finish r = mpc_i2c_finish(s, a[10], a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20]);
      printf("ok 10"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.i2c__rc); printf(" %lld", (long long)r.i2c__block); printf(" %lld", (long long)r.i2c__cntl_bits); printf(" %lld", (long long)r.i2c); printf(" %lld", (long long)r.i2c__waitq); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
