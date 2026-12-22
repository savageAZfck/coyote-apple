#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "max3421_of_vbus_en_pin.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "max3421_of_vbus_en_pin") == 0 && n == 22) {
      St_max3421_of_vbus_en_pin s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.pdata = a[5];
      s.dev__of_node = a[6];
      s.dev = a[7];
      s.pdata__vbus_gpout = a[8];
      s.pdata__vbus_active_level = a[9];
      s.ext_ret_0 = a[10];
      St_max3421_of_vbus_en_pin r = max3421_of_vbus_en_pin(s, a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21]);
      printf("ok 11"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.pdata); printf(" %lld", (long long)r.dev__of_node); printf(" %lld", (long long)r.dev); printf(" %lld", (long long)r.pdata__vbus_gpout); printf(" %lld", (long long)r.pdata__vbus_active_level); printf(" %lld", (long long)r.ext_ret_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
