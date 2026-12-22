#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "hub_descriptor.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "hub_descriptor") == 0 && n == 20) {
      St_hub_descriptor s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.desc = a[5];
      s.desc__bDescriptorType = a[6];
      s.desc__bDescLength = a[7];
      s.desc__wHubCharacteristics = a[8];
      s.desc__bNbrPorts = a[9];
      St_hub_descriptor r = hub_descriptor(s, a[10], a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19]);
      printf("ok 10"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.desc); printf(" %lld", (long long)r.desc__bDescriptorType); printf(" %lld", (long long)r.desc__bDescLength); printf(" %lld", (long long)r.desc__wHubCharacteristics); printf(" %lld", (long long)r.desc__bNbrPorts); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
