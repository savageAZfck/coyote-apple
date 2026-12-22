#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "wx_set_itr.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "wx_set_itr") == 0 && n == 26) {
      St_wx_set_itr s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.q_vector__adaptive_itr = a[5];
      s.q_vector__rx = a[6];
      s.q_vector__tx = a[7];
      s.q_vector__itr = a[8];
      s.q_vector__pdev__is_virtfn = a[9];
      s.q_vector = a[10];
      s.ext_ret_0 = a[11];
      s.ext_ret_1 = a[12];
      St_wx_set_itr r = wx_set_itr(s, a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25]);
      printf("ok 13"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.q_vector__adaptive_itr); printf(" %lld", (long long)r.q_vector__rx); printf(" %lld", (long long)r.q_vector__tx); printf(" %lld", (long long)r.q_vector__itr); printf(" %lld", (long long)r.q_vector__pdev__is_virtfn); printf(" %lld", (long long)r.q_vector); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
