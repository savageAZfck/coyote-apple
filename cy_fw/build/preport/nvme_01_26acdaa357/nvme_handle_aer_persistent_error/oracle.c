#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "nvme_handle_aer_persistent_error.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "nvme_handle_aer_persistent_error") == 0 && n == 14) {
      St_nvme_handle_aer_persistent_error s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.ctrl__device = a[5];
      s.ctrl = a[6];
      St_nvme_handle_aer_persistent_error r = nvme_handle_aer_persistent_error(s, a[7], a[8], a[9], a[10], a[11], a[12], a[13]);
      printf("ok 7"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.ctrl__device); printf(" %lld", (long long)r.ctrl); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
