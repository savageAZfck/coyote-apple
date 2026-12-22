#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "queue_command.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "queue_command") == 0 && n == 41) {
      St_queue_command s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.xhci__cmd_ring_reserved_trbs = a[5];
      s.xhci__xhc_state = a[6];
      s.xhci = a[7];
      s.xhci__cmd_ring = a[8];
      s.cmd__command_trb = a[9];
      s.xhci__cmd_ring__enqueue = a[10];
      s.xhci__cmd_list = a[11];
      s.xhci__current_cmd = a[12];
      s.cmd = a[13];
      s.cmd__cmd_list = a[14];
      s.xhci__cmd_ring__cycle_state = a[15];
      s.ext_ret_0 = a[16];
      s.ext_ret_1 = a[17];
      St_queue_command r = queue_command(s, a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32], a[33], a[34], a[35], a[36], a[37], a[38], a[39], a[40]);
      printf("ok 18"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.xhci__cmd_ring_reserved_trbs); printf(" %lld", (long long)r.xhci__xhc_state); printf(" %lld", (long long)r.xhci); printf(" %lld", (long long)r.xhci__cmd_ring); printf(" %lld", (long long)r.cmd__command_trb); printf(" %lld", (long long)r.xhci__cmd_ring__enqueue); printf(" %lld", (long long)r.xhci__cmd_list); printf(" %lld", (long long)r.xhci__current_cmd); printf(" %lld", (long long)r.cmd); printf(" %lld", (long long)r.cmd__cmd_list); printf(" %lld", (long long)r.xhci__cmd_ring__cycle_state); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
