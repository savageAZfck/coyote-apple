#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "i801_isr.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "i801_isr") == 0 && n == 37) {
      St_i801_isr s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.dev_id__pci_dev = a[5];
      s.dev_id__features = a[6];
      s.dev_id = a[7];
      s.dev_id__status = a[8];
      s.dev_id__done = a[9];
      s.ext_ret_0 = a[10];
      s.mmio_in_0 = a[11];
      s.ext_ret_1 = a[12];
      s.ext_ret_2 = a[13];
      s.mmio_in_1 = a[14];
      s.ext_ret_3 = a[15];
      s.mmio_out_0 = a[16];
      s.mmio_addr_0 = a[17];
      St_i801_isr r = i801_isr(s, a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32], a[33], a[34], a[35], a[36]);
      printf("ok 18"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.dev_id__pci_dev); printf(" %lld", (long long)r.dev_id__features); printf(" %lld", (long long)r.dev_id); printf(" %lld", (long long)r.dev_id__status); printf(" %lld", (long long)r.dev_id__done); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.mmio_in_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf(" %lld", (long long)r.mmio_in_1); printf(" %lld", (long long)r.ext_ret_3); printf(" %lld", (long long)r.mmio_out_0); printf(" %lld", (long long)r.mmio_addr_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
