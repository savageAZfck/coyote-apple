#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sdhci_msm_dump_vendor_regs.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "sdhci_msm_dump_vendor_regs") == 0 && n == 48) {
      St_sdhci_msm_dump_vendor_regs s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.host__ioaddr = a[5];
      s.host__core_dll_status = a[6];
      s.host__core_dll_config = a[7];
      s.host__core_dll_config_2 = a[8];
      s.host__core_dll_config_3 = a[9];
      s.host__core_dll_usr_ctl = a[10];
      s.host__core_ddr_config = a[11];
      s.host__core_vendor_spec = a[12];
      s.host__core_vendor_spec_func2 = a[13];
      s.host__core_vendor_spec3 = a[14];
      s.ext_ret_0 = a[15];
      s.ext_ret_1 = a[16];
      s.ext_ret_2 = a[17];
      s.ext_ret_3 = a[18];
      s.ext_ret_4 = a[19];
      s.ext_ret_5 = a[20];
      s.ext_ret_6 = a[21];
      s.ext_ret_7 = a[22];
      s.ext_ret_8 = a[23];
      St_sdhci_msm_dump_vendor_regs r = sdhci_msm_dump_vendor_regs(s, a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32], a[33], a[34], a[35], a[36], a[37], a[38], a[39], a[40], a[41], a[42], a[43], a[44], a[45], a[46], a[47]);
      printf("ok 24"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.host__ioaddr); printf(" %lld", (long long)r.host__core_dll_status); printf(" %lld", (long long)r.host__core_dll_config); printf(" %lld", (long long)r.host__core_dll_config_2); printf(" %lld", (long long)r.host__core_dll_config_3); printf(" %lld", (long long)r.host__core_dll_usr_ctl); printf(" %lld", (long long)r.host__core_ddr_config); printf(" %lld", (long long)r.host__core_vendor_spec); printf(" %lld", (long long)r.host__core_vendor_spec_func2); printf(" %lld", (long long)r.host__core_vendor_spec3); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf(" %lld", (long long)r.ext_ret_3); printf(" %lld", (long long)r.ext_ret_4); printf(" %lld", (long long)r.ext_ret_5); printf(" %lld", (long long)r.ext_ret_6); printf(" %lld", (long long)r.ext_ret_7); printf(" %lld", (long long)r.ext_ret_8); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
