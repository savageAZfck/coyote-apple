#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "xhci_handle_halted_endpoint.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "xhci_handle_halted_endpoint") == 0 && n == 33) {
      St_xhci_handle_halted_endpoint s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.ep__vdev__slot_id = a[5];
      s.ep__vdev__flags = a[6];
      s.ep__ep_state = a[7];
      s.td = a[8];
      s.td__cancelled_td_list = a[9];
      s.ep__cancelled_td_list = a[10];
      s.td__cancel_status = a[11];
      s.xhci = a[12];
      s.ep__ep_index = a[13];
      s.ext_ret_0 = a[14];
      s.ext_ret_1 = a[15];
      St_xhci_handle_halted_endpoint r = xhci_handle_halted_endpoint(s, a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32]);
      printf("ok 16"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.ep__vdev__slot_id); printf(" %lld", (long long)r.ep__vdev__flags); printf(" %lld", (long long)r.ep__ep_state); printf(" %lld", (long long)r.td); printf(" %lld", (long long)r.td__cancelled_td_list); printf(" %lld", (long long)r.ep__cancelled_td_list); printf(" %lld", (long long)r.td__cancel_status); printf(" %lld", (long long)r.xhci); printf(" %lld", (long long)r.ep__ep_index); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
