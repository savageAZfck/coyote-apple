#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "qcom_spi_read_page.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "qcom_spi_read_page") == 0 && n == 28) {
      St_qcom_spi_read_page s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.snandc__qspi__page_rw = a[5];
      s.snandc__qspi__raw_rw = a[6];
      s.snandc = a[7];
      s.op = a[8];
      s.snandc__qspi__oob_rw = a[9];
      s.ext_ret_0 = a[10];
      s.ext_ret_1 = a[11];
      s.ext_ret_2 = a[12];
      s.ext_ret_3 = a[13];
      St_qcom_spi_read_page r = qcom_spi_read_page(s, a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27]);
      printf("ok 14"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.snandc__qspi__page_rw); printf(" %lld", (long long)r.snandc__qspi__raw_rw); printf(" %lld", (long long)r.snandc); printf(" %lld", (long long)r.op); printf(" %lld", (long long)r.snandc__qspi__oob_rw); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf(" %lld", (long long)r.ext_ret_3); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
