#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "max3421_start.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "max3421_start") == 0 && n == 22) {
      St_max3421_start s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.hcd__lock = a[5];
      s.hcd__rh_state = a[6];
      s.hcd__ep_list = a[7];
      s.hcd__power_budget = a[8];
      s.hcd__state = a[9];
      s.hcd__uses_new_polling = a[10];
      St_max3421_start r = max3421_start(s, a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21]);
      printf("ok 11"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.hcd__lock); printf(" %lld", (long long)r.hcd__rh_state); printf(" %lld", (long long)r.hcd__ep_list); printf(" %lld", (long long)r.hcd__power_budget); printf(" %lld", (long long)r.hcd__state); printf(" %lld", (long long)r.hcd__uses_new_polling); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
