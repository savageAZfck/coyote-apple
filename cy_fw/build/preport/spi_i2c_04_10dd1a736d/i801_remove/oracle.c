#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "i801_remove.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "i801_remove") == 0 && n == 20) {
      St_i801_remove s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.dev = a[5];
      s.dev__adapter = a[6];
      s.dev__tco_pdev = a[7];
      s.dev__acpi_reserved = a[8];
      s.dev__dev = a[9];
      St_i801_remove r = i801_remove(s, a[10], a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19]);
      printf("ok 10"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.dev); printf(" %lld", (long long)r.dev__adapter); printf(" %lld", (long long)r.dev__tco_pdev); printf(" %lld", (long long)r.dev__acpi_reserved); printf(" %lld", (long long)r.dev__dev); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
