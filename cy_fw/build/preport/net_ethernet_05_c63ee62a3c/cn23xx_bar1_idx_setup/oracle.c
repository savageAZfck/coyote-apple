#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "cn23xx_bar1_idx_setup.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "cn23xx_bar1_idx_setup") == 0 && n == 33) {
      St_cn23xx_bar1_idx_setup s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.oct = a[5];
      s.oct__pcie_port = a[6];
      s.ext_ret_0 = a[7];
      s.ext_ret_1 = a[8];
      s.ext_ret_2 = a[9];
      s.ext_ret_3 = a[10];
      s.ext_ret_4 = a[11];
      s.ext_ret_5 = a[12];
      s.ext_ret_6 = a[13];
      s.ext_ret_7 = a[14];
      St_cn23xx_bar1_idx_setup r = cn23xx_bar1_idx_setup(s, a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32]);
      printf("ok 15"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.oct); printf(" %lld", (long long)r.oct__pcie_port); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf(" %lld", (long long)r.ext_ret_3); printf(" %lld", (long long)r.ext_ret_4); printf(" %lld", (long long)r.ext_ret_5); printf(" %lld", (long long)r.ext_ret_6); printf(" %lld", (long long)r.ext_ret_7); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
