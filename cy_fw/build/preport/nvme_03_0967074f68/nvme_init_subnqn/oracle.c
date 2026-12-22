#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "nvme_init_subnqn.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "nvme_init_subnqn") == 0 && n == 34) {
      St_nvme_init_subnqn s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.ctrl__quirks = a[5];
      s.id__subnqn = a[6];
      s.subsys__subnqn = a[7];
      s.ctrl__vs = a[8];
      s.ctrl__device = a[9];
      s.id__vid = a[10];
      s.id__ssvid = a[11];
      s.id__sn = a[12];
      s.id__mn = a[13];
      s.ext_ret_0 = a[14];
      s.ext_ret_1 = a[15];
      s.ext_ret_2 = a[16];
      St_nvme_init_subnqn r = nvme_init_subnqn(s, a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32], a[33]);
      printf("ok 17"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.ctrl__quirks); printf(" %lld", (long long)r.id__subnqn); printf(" %lld", (long long)r.subsys__subnqn); printf(" %lld", (long long)r.ctrl__vs); printf(" %lld", (long long)r.ctrl__device); printf(" %lld", (long long)r.id__vid); printf(" %lld", (long long)r.id__ssvid); printf(" %lld", (long long)r.id__sn); printf(" %lld", (long long)r.id__mn); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
