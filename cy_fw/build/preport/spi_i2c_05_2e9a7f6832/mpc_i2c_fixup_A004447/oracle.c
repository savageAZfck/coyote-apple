#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "mpc_i2c_fixup_A004447.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "mpc_i2c_fixup_A004447") == 0 && n == 30) {
      St_mpc_i2c_fixup_A004447 s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.i2c = a[5];
      s.i2c__dev = a[6];
      s.i2c__base = a[7];
      s.ext_ret_0 = a[8];
      s.mmio_in_0 = a[9];
      s.ext_ret_1 = a[10];
      s.mmio_in_1 = a[11];
      s.ext_ret_2 = a[12];
      s.mmio_in_2 = a[13];
      s.ext_ret_3 = a[14];
      St_mpc_i2c_fixup_A004447 r = mpc_i2c_fixup_A004447(s, a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29]);
      printf("ok 15"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.i2c); printf(" %lld", (long long)r.i2c__dev); printf(" %lld", (long long)r.i2c__base); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.mmio_in_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.mmio_in_1); printf(" %lld", (long long)r.ext_ret_2); printf(" %lld", (long long)r.mmio_in_2); printf(" %lld", (long long)r.ext_ret_3); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
