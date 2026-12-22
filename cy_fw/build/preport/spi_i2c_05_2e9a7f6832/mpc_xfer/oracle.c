#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "mpc_xfer.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "mpc_xfer") == 0 && n == 23) {
      St_mpc_xfer s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.adap__dev = a[5];
      s.msgs = a[6];
      s.adap__msgs = a[7];
      s.adap__num_msgs = a[8];
      s.adap = a[9];
      s.ext_ret_0 = a[10];
      St_mpc_xfer r = mpc_xfer(s, a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22]);
      printf("ok 11"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.adap__dev); printf(" %lld", (long long)r.msgs); printf(" %lld", (long long)r.adap__msgs); printf(" %lld", (long long)r.adap__num_msgs); printf(" %lld", (long long)r.adap); printf(" %lld", (long long)r.ext_ret_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
