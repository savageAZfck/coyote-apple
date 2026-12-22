#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "mmc_davinci_enable_sdio_irq.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "mmc_davinci_enable_sdio_irq") == 0 && n == 35) {
      St_mmc_davinci_enable_sdio_irq s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.mmc__base = a[5];
      s.mmc__mmc = a[6];
      s.mmc__sdio_int = a[7];
      s.mmio_in_0 = a[8];
      s.mmio_out_0 = a[9];
      s.mmio_addr_0 = a[10];
      s.mmio_in_1 = a[11];
      s.mmio_out_1 = a[12];
      s.mmio_addr_1 = a[13];
      s.mmio_in_2 = a[14];
      s.mmio_out_2 = a[15];
      s.mmio_addr_2 = a[16];
      St_mmc_davinci_enable_sdio_irq r = mmc_davinci_enable_sdio_irq(s, a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32], a[33], a[34]);
      printf("ok 17"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.mmc__base); printf(" %lld", (long long)r.mmc__mmc); printf(" %lld", (long long)r.mmc__sdio_int); printf(" %lld", (long long)r.mmio_in_0); printf(" %lld", (long long)r.mmio_out_0); printf(" %lld", (long long)r.mmio_addr_0); printf(" %lld", (long long)r.mmio_in_1); printf(" %lld", (long long)r.mmio_out_1); printf(" %lld", (long long)r.mmio_addr_1); printf(" %lld", (long long)r.mmio_in_2); printf(" %lld", (long long)r.mmio_out_2); printf(" %lld", (long long)r.mmio_addr_2); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
