#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "qcom_spi_block_erase.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "qcom_spi_block_erase") == 0 && n == 42) {
      St_qcom_spi_block_erase s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.snandc__buf_count = a[5];
      s.snandc__buf_start = a[6];
      s.snandc = a[7];
      s.snandc__regs__cmd = a[8];
      s.snandc__qspi__cmd = a[9];
      s.snandc__regs__addr0 = a[10];
      s.snandc__qspi__addr1 = a[11];
      s.snandc__regs__addr1 = a[12];
      s.snandc__qspi__addr2 = a[13];
      s.snandc__regs__cfg0 = a[14];
      s.snandc__cfg0_raw = a[15];
      s.snandc__regs__cfg1 = a[16];
      s.snandc__cfg1_raw = a[17];
      s.snandc__regs__exec = a[18];
      s.snandc__dev = a[19];
      s.ext_ret_0 = a[20];
      St_qcom_spi_block_erase r = qcom_spi_block_erase(s, a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32], a[33], a[34], a[35], a[36], a[37], a[38], a[39], a[40], a[41]);
      printf("ok 21"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.snandc__buf_count); printf(" %lld", (long long)r.snandc__buf_start); printf(" %lld", (long long)r.snandc); printf(" %lld", (long long)r.snandc__regs__cmd); printf(" %lld", (long long)r.snandc__qspi__cmd); printf(" %lld", (long long)r.snandc__regs__addr0); printf(" %lld", (long long)r.snandc__qspi__addr1); printf(" %lld", (long long)r.snandc__regs__addr1); printf(" %lld", (long long)r.snandc__qspi__addr2); printf(" %lld", (long long)r.snandc__regs__cfg0); printf(" %lld", (long long)r.snandc__cfg0_raw); printf(" %lld", (long long)r.snandc__regs__cfg1); printf(" %lld", (long long)r.snandc__cfg1_raw); printf(" %lld", (long long)r.snandc__regs__exec); printf(" %lld", (long long)r.snandc__dev); printf(" %lld", (long long)r.ext_ret_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
