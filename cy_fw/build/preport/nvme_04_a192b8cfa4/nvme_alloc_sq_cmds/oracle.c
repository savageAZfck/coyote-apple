#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "nvme_alloc_sq_cmds.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "nvme_alloc_sq_cmds") == 0 && n == 39) {
      St_nvme_alloc_sq_cmds s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.dev__cmb_use_sqes = a[5];
      s.dev__cmbsz = a[6];
      s.nvmeq__sq_cmds = a[7];
      s.dev = a[8];
      s.nvmeq = a[9];
      s.nvmeq__sq_dma_addr = a[10];
      s.nvmeq__flags = a[11];
      s.dev__dev = a[12];
      s.ext_ret_0 = a[13];
      s.ext_ret_1 = a[14];
      s.ext_ret_2 = a[15];
      s.ext_ret_3 = a[16];
      s.ext_ret_4 = a[17];
      s.dma_live_0 = a[18];
      St_nvme_alloc_sq_cmds r = nvme_alloc_sq_cmds(s, a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32], a[33], a[34], a[35], a[36], a[37], a[38]);
      printf("ok 19"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.dev__cmb_use_sqes); printf(" %lld", (long long)r.dev__cmbsz); printf(" %lld", (long long)r.nvmeq__sq_cmds); printf(" %lld", (long long)r.dev); printf(" %lld", (long long)r.nvmeq); printf(" %lld", (long long)r.nvmeq__sq_dma_addr); printf(" %lld", (long long)r.nvmeq__flags); printf(" %lld", (long long)r.dev__dev); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf(" %lld", (long long)r.ext_ret_3); printf(" %lld", (long long)r.ext_ret_4); printf(" %lld", (long long)r.dma_live_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
