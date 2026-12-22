#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "macsec_aso_build_wqe_ctrl_seg.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "macsec_aso_build_wqe_ctrl_seg") == 0 && n == 70) {
      St_macsec_aso_build_wqe_ctrl_seg s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.aso_ctrl = a[5];
      s.aso_ctrl__va_l = a[6];
      s.macsec_aso__dma_addr = a[7];
      s.aso_ctrl__va_h = a[8];
      s.aso_ctrl__l_key = a[9];
      s.macsec_aso__mkey = a[10];
      s.param = a[11];
      s.aso_ctrl__data_mask_mode = a[12];
      s.param__data_mask_mode = a[13];
      s.aso_ctrl__condition_1_0_operand = a[14];
      s.param__condition_1_operand = a[15];
      s.param__condition_0_operand = a[16];
      s.aso_ctrl__condition_1_0_offset = a[17];
      s.param__condition_1_offset = a[18];
      s.param__condition_0_offset = a[19];
      s.aso_ctrl__data_offset_condition_operand = a[20];
      s.param__data_offset = a[21];
      s.param__condition_operand = a[22];
      s.aso_ctrl__condition_0_data = a[23];
      s.param__condition_0_data = a[24];
      s.aso_ctrl__condition_0_mask = a[25];
      s.param__condition_0_mask = a[26];
      s.aso_ctrl__condition_1_data = a[27];
      s.param__condition_1_data = a[28];
      s.aso_ctrl__condition_1_mask = a[29];
      s.param__condition_1_mask = a[30];
      s.aso_ctrl__bitwise_data = a[31];
      s.param__bitwise_data = a[32];
      s.aso_ctrl__data_mask = a[33];
      s.param__data_mask = a[34];
      St_macsec_aso_build_wqe_ctrl_seg r = macsec_aso_build_wqe_ctrl_seg(s, a[35], a[36], a[37], a[38], a[39], a[40], a[41], a[42], a[43], a[44], a[45], a[46], a[47], a[48], a[49], a[50], a[51], a[52], a[53], a[54], a[55], a[56], a[57], a[58], a[59], a[60], a[61], a[62], a[63], a[64], a[65], a[66], a[67], a[68], a[69]);
      printf("ok 35"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.aso_ctrl); printf(" %lld", (long long)r.aso_ctrl__va_l); printf(" %lld", (long long)r.macsec_aso__dma_addr); printf(" %lld", (long long)r.aso_ctrl__va_h); printf(" %lld", (long long)r.aso_ctrl__l_key); printf(" %lld", (long long)r.macsec_aso__mkey); printf(" %lld", (long long)r.param); printf(" %lld", (long long)r.aso_ctrl__data_mask_mode); printf(" %lld", (long long)r.param__data_mask_mode); printf(" %lld", (long long)r.aso_ctrl__condition_1_0_operand); printf(" %lld", (long long)r.param__condition_1_operand); printf(" %lld", (long long)r.param__condition_0_operand); printf(" %lld", (long long)r.aso_ctrl__condition_1_0_offset); printf(" %lld", (long long)r.param__condition_1_offset); printf(" %lld", (long long)r.param__condition_0_offset); printf(" %lld", (long long)r.aso_ctrl__data_offset_condition_operand); printf(" %lld", (long long)r.param__data_offset); printf(" %lld", (long long)r.param__condition_operand); printf(" %lld", (long long)r.aso_ctrl__condition_0_data); printf(" %lld", (long long)r.param__condition_0_data); printf(" %lld", (long long)r.aso_ctrl__condition_0_mask); printf(" %lld", (long long)r.param__condition_0_mask); printf(" %lld", (long long)r.aso_ctrl__condition_1_data); printf(" %lld", (long long)r.param__condition_1_data); printf(" %lld", (long long)r.aso_ctrl__condition_1_mask); printf(" %lld", (long long)r.param__condition_1_mask); printf(" %lld", (long long)r.aso_ctrl__bitwise_data); printf(" %lld", (long long)r.param__bitwise_data); printf(" %lld", (long long)r.aso_ctrl__data_mask); printf(" %lld", (long long)r.param__data_mask); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
