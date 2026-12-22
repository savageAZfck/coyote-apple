#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "dw_spi_dma_transfer.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "dw_spi_dma_transfer") == 0 && n == 34) {
      St_dw_spi_dma_transfer s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.xfer__tx_sg = a[5];
      s.xfer__rx_sg = a[6];
      s.dws__dma_sg_burst = a[7];
      s.xfer__rx_buf = a[8];
      s.dws = a[9];
      s.xfer = a[10];
      s.dws__ctlr__cur_msg__status = a[11];
      s.ext_ret_0 = a[12];
      s.ext_ret_1 = a[13];
      s.ext_ret_2 = a[14];
      s.ext_ret_3 = a[15];
      s.ext_ret_4 = a[16];
      St_dw_spi_dma_transfer r = dw_spi_dma_transfer(s, a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32], a[33]);
      printf("ok 17"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.xfer__tx_sg); printf(" %lld", (long long)r.xfer__rx_sg); printf(" %lld", (long long)r.dws__dma_sg_burst); printf(" %lld", (long long)r.xfer__rx_buf); printf(" %lld", (long long)r.dws); printf(" %lld", (long long)r.xfer); printf(" %lld", (long long)r.dws__ctlr__cur_msg__status); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf(" %lld", (long long)r.ext_ret_3); printf(" %lld", (long long)r.ext_ret_4); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
