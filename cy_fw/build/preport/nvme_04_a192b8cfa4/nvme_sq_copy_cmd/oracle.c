#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "nvme_sq_copy_cmd.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "nvme_sq_copy_cmd") == 0 && n == 22) {
      St_nvme_sq_copy_cmd s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.nvmeq__sq_cmds = a[5];
      s.nvmeq__sq_tail = a[6];
      s.nvmeq__sqes = a[7];
      s.cmd = a[8];
      s.nvmeq__q_depth = a[9];
      s.ext_ret_0 = a[10];
      St_nvme_sq_copy_cmd r = nvme_sq_copy_cmd(s, a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21]);
      printf("ok 11"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.nvmeq__sq_cmds); printf(" %lld", (long long)r.nvmeq__sq_tail); printf(" %lld", (long long)r.nvmeq__sqes); printf(" %lld", (long long)r.cmd); printf(" %lld", (long long)r.nvmeq__q_depth); printf(" %lld", (long long)r.ext_ret_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
