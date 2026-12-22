#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "xhci_clear_interrupt_pending.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "xhci_clear_interrupt_pending") == 0 && n == 22) {
      St_xhci_clear_interrupt_pending s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.ir__ip_autoclear = a[5];
      s.ir__ir_set__iman = a[6];
      s.mmio_in_0 = a[7];
      s.mmio_out_0 = a[8];
      s.mmio_addr_0 = a[9];
      s.mmio_in_1 = a[10];
      St_xhci_clear_interrupt_pending r = xhci_clear_interrupt_pending(s, a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21]);
      printf("ok 11"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.ir__ip_autoclear); printf(" %lld", (long long)r.ir__ir_set__iman); printf(" %lld", (long long)r.mmio_in_0); printf(" %lld", (long long)r.mmio_out_0); printf(" %lld", (long long)r.mmio_addr_0); printf(" %lld", (long long)r.mmio_in_1); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
