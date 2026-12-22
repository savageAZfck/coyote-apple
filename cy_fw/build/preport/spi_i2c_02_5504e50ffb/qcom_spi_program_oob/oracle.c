#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "qcom_spi_program_oob.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "qcom_spi_program_oob") == 0 && n == 66) {
      St_qcom_spi_program_oob s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.snandc__qspi__num_cw = a[5];
      s.snandc__cfg0 = a[6];
      s.snandc__cfg1 = a[7];
      s.snandc__ecc_bch_cfg = a[8];
      s.snandc__ecc_buf_cfg = a[9];
      s.snandc__cw_size = a[10];
      s.oob_buf = a[11];
      s.snandc__qspi__data_buf = a[12];
      s.snandc__buf_count = a[13];
      s.snandc__buf_start = a[14];
      s.snandc = a[15];
      s.snandc__regs__addr0 = a[16];
      s.snandc__qspi__addr1 = a[17];
      s.snandc__regs__addr1 = a[18];
      s.snandc__qspi__addr2 = a[19];
      s.snandc__regs__cmd = a[20];
      s.snandc__qspi__cmd = a[21];
      s.snandc__regs__cfg0 = a[22];
      s.snandc__regs__cfg1 = a[23];
      s.snandc__regs__ecc_bch_cfg = a[24];
      s.snandc__regs__ecc_buf_cfg = a[25];
      s.snandc__regs__exec = a[26];
      s.snandc__qspi__mtd__oobavail = a[27];
      s.snandc__data_buffer = a[28];
      s.snandc__cw_data = a[29];
      s.snandc__qspi__mtd = a[30];
      s.snandc__dev = a[31];
      s.ext_ret_0 = a[32];
      St_qcom_spi_program_oob r = qcom_spi_program_oob(s, a[33], a[34], a[35], a[36], a[37], a[38], a[39], a[40], a[41], a[42], a[43], a[44], a[45], a[46], a[47], a[48], a[49], a[50], a[51], a[52], a[53], a[54], a[55], a[56], a[57], a[58], a[59], a[60], a[61], a[62], a[63], a[64], a[65]);
      printf("ok 33"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.snandc__qspi__num_cw); printf(" %lld", (long long)r.snandc__cfg0); printf(" %lld", (long long)r.snandc__cfg1); printf(" %lld", (long long)r.snandc__ecc_bch_cfg); printf(" %lld", (long long)r.snandc__ecc_buf_cfg); printf(" %lld", (long long)r.snandc__cw_size); printf(" %lld", (long long)r.oob_buf); printf(" %lld", (long long)r.snandc__qspi__data_buf); printf(" %lld", (long long)r.snandc__buf_count); printf(" %lld", (long long)r.snandc__buf_start); printf(" %lld", (long long)r.snandc); printf(" %lld", (long long)r.snandc__regs__addr0); printf(" %lld", (long long)r.snandc__qspi__addr1); printf(" %lld", (long long)r.snandc__regs__addr1); printf(" %lld", (long long)r.snandc__qspi__addr2); printf(" %lld", (long long)r.snandc__regs__cmd); printf(" %lld", (long long)r.snandc__qspi__cmd); printf(" %lld", (long long)r.snandc__regs__cfg0); printf(" %lld", (long long)r.snandc__regs__cfg1); printf(" %lld", (long long)r.snandc__regs__ecc_bch_cfg); printf(" %lld", (long long)r.snandc__regs__ecc_buf_cfg); printf(" %lld", (long long)r.snandc__regs__exec); printf(" %lld", (long long)r.snandc__qspi__mtd__oobavail); printf(" %lld", (long long)r.snandc__data_buffer); printf(" %lld", (long long)r.snandc__cw_data); printf(" %lld", (long long)r.snandc__qspi__mtd); printf(" %lld", (long long)r.snandc__dev); printf(" %lld", (long long)r.ext_ret_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
