#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "xhci_update_erst_dequeue.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "xhci_update_erst_dequeue") == 0 && n == 25) {
      St_xhci_update_erst_dequeue s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.xhci = a[5];
      s.ir__ir_set__erst_dequeue = a[6];
      s.ir__event_ring__deq_seg = a[7];
      s.ir__event_ring__dequeue = a[8];
      s.ir__event_ring__deq_seg__num = a[9];
      s.ext_ret_0 = a[10];
      s.ext_ret_1 = a[11];
      St_xhci_update_erst_dequeue r = xhci_update_erst_dequeue(s, a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24]);
      printf("ok 12"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.xhci); printf(" %lld", (long long)r.ir__ir_set__erst_dequeue); printf(" %lld", (long long)r.ir__event_ring__deq_seg); printf(" %lld", (long long)r.ir__event_ring__dequeue); printf(" %lld", (long long)r.ir__event_ring__deq_seg__num); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
