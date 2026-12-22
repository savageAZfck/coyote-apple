#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "rzv2h_rspi_transfer_pio.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "rzv2h_rspi_transfer_pio") == 0 && n == 19) {
      St_rzv2h_rspi_transfer_pio s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.rspi = a[5];
      s.transfer__tx_buf = a[6];
      s.transfer__rx_buf = a[7];
      s.ext_ret_0 = a[8];
      St_rzv2h_rspi_transfer_pio r = rzv2h_rspi_transfer_pio(s, a[9], a[10], a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18]);
      printf("ok 9"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.rspi); printf(" %lld", (long long)r.transfer__tx_buf); printf(" %lld", (long long)r.transfer__rx_buf); printf(" %lld", (long long)r.ext_ret_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
