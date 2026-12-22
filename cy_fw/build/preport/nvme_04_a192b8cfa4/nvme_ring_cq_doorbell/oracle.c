#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "nvme_ring_cq_doorbell.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "nvme_ring_cq_doorbell") == 0 && n == 26) {
      St_nvme_ring_cq_doorbell s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.nvmeq__cq_head = a[5];
      s.nvmeq__dbbuf_cq_db = a[6];
      s.nvmeq__dbbuf_cq_ei = a[7];
      s.nvmeq__q_db = a[8];
      s.nvmeq__dev__db_stride = a[9];
      s.ext_ret_0 = a[10];
      s.mmio_out_0 = a[11];
      s.mmio_addr_0 = a[12];
      St_nvme_ring_cq_doorbell r = nvme_ring_cq_doorbell(s, a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25]);
      printf("ok 13"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.nvmeq__cq_head); printf(" %lld", (long long)r.nvmeq__dbbuf_cq_db); printf(" %lld", (long long)r.nvmeq__dbbuf_cq_ei); printf(" %lld", (long long)r.nvmeq__q_db); printf(" %lld", (long long)r.nvmeq__dev__db_stride); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.mmio_out_0); printf(" %lld", (long long)r.mmio_addr_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
