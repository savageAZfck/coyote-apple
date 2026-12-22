#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "acpm_wait_for_queue_slots.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "acpm_wait_for_queue_slots") == 0 && n == 21) {
      St_acpm_wait_for_queue_slots s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.achan__rx = a[5];
      s.achan__acpm__dev = a[6];
      s.achan__tx = a[7];
      s.ext_ret_0 = a[8];
      s.ext_ret_1 = a[9];
      St_acpm_wait_for_queue_slots r = acpm_wait_for_queue_slots(s, a[10], a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20]);
      printf("ok 10"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.achan__rx); printf(" %lld", (long long)r.achan__acpm__dev); printf(" %lld", (long long)r.achan__tx); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
