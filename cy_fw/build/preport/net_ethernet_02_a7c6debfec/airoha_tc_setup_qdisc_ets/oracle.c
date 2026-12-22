#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "airoha_tc_setup_qdisc_ets.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "airoha_tc_setup_qdisc_ets") == 0 && n == 34) {
      St_airoha_tc_setup_qdisc_ets s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.opt__parent = a[5];
      s.opt__handle = a[6];
      s.opt__command = a[7];
      s.dev = a[8];
      s.opt = a[9];
      s.ext_ret_0 = a[10];
      s.ext_ret_1 = a[11];
      s.ext_ret_2 = a[12];
      s.ext_ret_3 = a[13];
      s.ext_ret_4 = a[14];
      s.ext_ret_5 = a[15];
      s.ext_ret_6 = a[16];
      St_airoha_tc_setup_qdisc_ets r = airoha_tc_setup_qdisc_ets(s, a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32], a[33]);
      printf("ok 17"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.opt__parent); printf(" %lld", (long long)r.opt__handle); printf(" %lld", (long long)r.opt__command); printf(" %lld", (long long)r.dev); printf(" %lld", (long long)r.opt); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf(" %lld", (long long)r.ext_ret_3); printf(" %lld", (long long)r.ext_ret_4); printf(" %lld", (long long)r.ext_ret_5); printf(" %lld", (long long)r.ext_ret_6); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
