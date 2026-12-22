#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "rzv2h_rspi_transfer_one.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "rzv2h_rspi_transfer_one") == 0 && n == 32) {
      St_rzv2h_rspi_transfer_one s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.controller = a[5];
      s.spi = a[6];
      s.transfer = a[7];
      s.transfer__effective_speed_hz = a[8];
      s.controller__freq = a[9];
      s.transfer__len = a[10];
      s.controller__bytes_per_word = a[11];
      s.transfer__error = a[12];
      s.ext_ret_0 = a[13];
      s.ext_ret_1 = a[14];
      s.ext_ret_2 = a[15];
      St_rzv2h_rspi_transfer_one r = rzv2h_rspi_transfer_one(s, a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31]);
      printf("ok 16"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.controller); printf(" %lld", (long long)r.spi); printf(" %lld", (long long)r.transfer); printf(" %lld", (long long)r.transfer__effective_speed_hz); printf(" %lld", (long long)r.controller__freq); printf(" %lld", (long long)r.transfer__len); printf(" %lld", (long long)r.controller__bytes_per_word); printf(" %lld", (long long)r.transfer__error); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
