#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "cn23xx_interrupt_handler.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "cn23xx_interrupt_handler") == 0 && n == 28) {
      St_cn23xx_interrupt_handler s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.dev__pci_dev__dev = a[5];
      s.dev = a[6];
      s.dev__intr_sum_reg64 = a[7];
      s.dev__int_status = a[8];
      s.dev__octeon_id = a[9];
      s.dev__msix_on = a[10];
      s.mmio_in_0 = a[11];
      s.mmio_out_0 = a[12];
      s.mmio_addr_0 = a[13];
      St_cn23xx_interrupt_handler r = cn23xx_interrupt_handler(s, a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27]);
      printf("ok 14"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.dev__pci_dev__dev); printf(" %lld", (long long)r.dev); printf(" %lld", (long long)r.dev__intr_sum_reg64); printf(" %lld", (long long)r.dev__int_status); printf(" %lld", (long long)r.dev__octeon_id); printf(" %lld", (long long)r.dev__msix_on); printf(" %lld", (long long)r.mmio_in_0); printf(" %lld", (long long)r.mmio_out_0); printf(" %lld", (long long)r.mmio_addr_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
