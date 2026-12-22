#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "dwcmshc_k230_phy_init.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "dwcmshc_k230_phy_init") == 0 && n == 40) {
      St_dwcmshc_k230_phy_init s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.host = a[5];
      s.host__flags = a[6];
      s.host__mmc = a[7];
      s.ext_ret_0 = a[8];
      s.ext_ret_1 = a[9];
      s.ext_ret_2 = a[10];
      s.ext_ret_3 = a[11];
      s.ext_ret_4 = a[12];
      s.ext_ret_5 = a[13];
      s.ext_ret_6 = a[14];
      s.ext_ret_7 = a[15];
      s.ext_ret_8 = a[16];
      s.ext_ret_9 = a[17];
      s.ext_ret_10 = a[18];
      s.ext_ret_11 = a[19];
      St_dwcmshc_k230_phy_init r = dwcmshc_k230_phy_init(s, a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32], a[33], a[34], a[35], a[36], a[37], a[38], a[39]);
      printf("ok 20"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.host); printf(" %lld", (long long)r.host__flags); printf(" %lld", (long long)r.host__mmc); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf(" %lld", (long long)r.ext_ret_3); printf(" %lld", (long long)r.ext_ret_4); printf(" %lld", (long long)r.ext_ret_5); printf(" %lld", (long long)r.ext_ret_6); printf(" %lld", (long long)r.ext_ret_7); printf(" %lld", (long long)r.ext_ret_8); printf(" %lld", (long long)r.ext_ret_9); printf(" %lld", (long long)r.ext_ret_10); printf(" %lld", (long long)r.ext_ret_11); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
