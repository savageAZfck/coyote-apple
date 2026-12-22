#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "axi_chan_config_write.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "axi_chan_config_write") == 0 && n == 32) {
      St_axi_chan_config_write s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.config__dst_multblk_type = a[5];
      s.config__src_multblk_type = a[6];
      s.chan__chip__dw__hdata__reg_map_8_channels = a[7];
      s.chan__chip__dw__hdata__use_cfg2 = a[8];
      s.config__tt_fc = a[9];
      s.config__hs_sel_src = a[10];
      s.config__hs_sel_dst = a[11];
      s.config__src_per = a[12];
      s.config__dst_per = a[13];
      s.config__prior = a[14];
      s.chan = a[15];
      St_axi_chan_config_write r = axi_chan_config_write(s, a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31]);
      printf("ok 16"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.config__dst_multblk_type); printf(" %lld", (long long)r.config__src_multblk_type); printf(" %lld", (long long)r.chan__chip__dw__hdata__reg_map_8_channels); printf(" %lld", (long long)r.chan__chip__dw__hdata__use_cfg2); printf(" %lld", (long long)r.config__tt_fc); printf(" %lld", (long long)r.config__hs_sel_src); printf(" %lld", (long long)r.config__hs_sel_dst); printf(" %lld", (long long)r.config__src_per); printf(" %lld", (long long)r.config__dst_per); printf(" %lld", (long long)r.config__prior); printf(" %lld", (long long)r.chan); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
