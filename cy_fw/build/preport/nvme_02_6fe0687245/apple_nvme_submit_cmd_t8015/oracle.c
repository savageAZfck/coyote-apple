#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "apple_nvme_submit_cmd_t8015.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "apple_nvme_submit_cmd_t8015") == 0 && n == 30) {
      St_apple_nvme_submit_cmd_t8015 s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.q__lock = a[5];
      s.q__is_adminq = a[6];
      s.q__sqes = a[7];
      s.q__sq_tail = a[8];
      s.cmd = a[9];
      s.q__hw__max_queue_depth = a[10];
      s.q__sq_db = a[11];
      s.ext_ret_0 = a[12];
      s.mmio_out_0 = a[13];
      s.mmio_addr_0 = a[14];
      St_apple_nvme_submit_cmd_t8015 r = apple_nvme_submit_cmd_t8015(s, a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29]);
      printf("ok 15"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.q__lock); printf(" %lld", (long long)r.q__is_adminq); printf(" %lld", (long long)r.q__sqes); printf(" %lld", (long long)r.q__sq_tail); printf(" %lld", (long long)r.cmd); printf(" %lld", (long long)r.q__hw__max_queue_depth); printf(" %lld", (long long)r.q__sq_db); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.mmio_out_0); printf(" %lld", (long long)r.mmio_addr_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
