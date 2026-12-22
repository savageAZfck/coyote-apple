#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "qcom_spi_init.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "qcom_spi_init") == 0 && n == 22) {
      St_qcom_spi_init s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.snandc__regs__spi_cfg = a[5];
      s.snandc__regs__num_addr_cycle = a[6];
      s.snandc__regs__busy_wait_cnt = a[7];
      s.snandc = a[8];
      s.snandc__dev = a[9];
      s.ext_ret_0 = a[10];
      St_qcom_spi_init r = qcom_spi_init(s, a[11], a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21]);
      printf("ok 11"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.snandc__regs__spi_cfg); printf(" %lld", (long long)r.snandc__regs__num_addr_cycle); printf(" %lld", (long long)r.snandc__regs__busy_wait_cnt); printf(" %lld", (long long)r.snandc); printf(" %lld", (long long)r.snandc__dev); printf(" %lld", (long long)r.ext_ret_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
