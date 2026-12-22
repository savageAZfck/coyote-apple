#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "airoha_tc_htb_modify_queue.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "airoha_tc_htb_modify_queue") == 0 && n == 28) {
      St_airoha_tc_htb_modify_queue s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.opt__classid = a[5];
      s.opt__rate = a[6];
      s.opt__parent_classid = a[7];
      s.opt__extack = a[8];
      s.dev = a[9];
      s.opt__quantum = a[10];
      s.ext_ret_0 = a[11];
      s.ext_ret_1 = a[12];
      s.ext_ret_2 = a[13];
      St_airoha_tc_htb_modify_queue r = airoha_tc_htb_modify_queue(s, a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27]);
      printf("ok 14"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.opt__classid); printf(" %lld", (long long)r.opt__rate); printf(" %lld", (long long)r.opt__parent_classid); printf(" %lld", (long long)r.opt__extack); printf(" %lld", (long long)r.dev); printf(" %lld", (long long)r.opt__quantum); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
