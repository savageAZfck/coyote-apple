#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "vm_finalize_features.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "vm_finalize_features") == 0 && n == 38) {
      St_vm_finalize_features s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.vdev = a[5];
      s.vdev__version = a[6];
      s.vdev__dev = a[7];
      s.vdev__base = a[8];
      s.vdev__features = a[9];
      s.ext_ret_0 = a[10];
      s.mmio_out_0 = a[11];
      s.mmio_addr_0 = a[12];
      s.mmio_out_1 = a[13];
      s.mmio_addr_1 = a[14];
      s.mmio_out_2 = a[15];
      s.mmio_addr_2 = a[16];
      s.mmio_out_3 = a[17];
      s.mmio_addr_3 = a[18];
      St_vm_finalize_features r = vm_finalize_features(s, a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32], a[33], a[34], a[35], a[36], a[37]);
      printf("ok 19"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.vdev); printf(" %lld", (long long)r.vdev__version); printf(" %lld", (long long)r.vdev__dev); printf(" %lld", (long long)r.vdev__base); printf(" %lld", (long long)r.vdev__features); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.mmio_out_0); printf(" %lld", (long long)r.mmio_addr_0); printf(" %lld", (long long)r.mmio_out_1); printf(" %lld", (long long)r.mmio_addr_1); printf(" %lld", (long long)r.mmio_out_2); printf(" %lld", (long long)r.mmio_addr_2); printf(" %lld", (long long)r.mmio_out_3); printf(" %lld", (long long)r.mmio_addr_3); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
