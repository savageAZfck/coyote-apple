#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "nvme_remove_io_tag_set.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "nvme_remove_io_tag_set") == 0 && n == 16) {
      St_nvme_remove_io_tag_set s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.ctrl__ops__flags = a[5];
      s.ctrl__connect_q = a[6];
      s.ctrl__tagset = a[7];
      St_nvme_remove_io_tag_set r = nvme_remove_io_tag_set(s, a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15]);
      printf("ok 8"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.ctrl__ops__flags); printf(" %lld", (long long)r.ctrl__connect_q); printf(" %lld", (long long)r.ctrl__tagset); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
