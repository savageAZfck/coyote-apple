#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "rz_dmac_prepare_desc_for_memcpy.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "rz_dmac_prepare_desc_for_memcpy") == 0 && n == 38) {
      St_rz_dmac_prepare_desc_for_memcpy s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.channel__sa = a[5];
      s.channel__src = a[6];
      s.channel__da = a[7];
      s.channel__dest = a[8];
      s.channel__tb = a[9];
      s.channel__len = a[10];
      s.channel__chcfg = a[11];
      s.channel__chitvl = a[12];
      s.channel__chext = a[13];
      s.channel__header = a[14];
      s.channel__vc__chan = a[15];
      s.channel__index = a[16];
      s.channel__vc__chan__info__default_dma_req_no = a[17];
      s.channel__chctrl = a[18];
      St_rz_dmac_prepare_desc_for_memcpy r = rz_dmac_prepare_desc_for_memcpy(s, a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32], a[33], a[34], a[35], a[36], a[37]);
      printf("ok 19"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.channel__sa); printf(" %lld", (long long)r.channel__src); printf(" %lld", (long long)r.channel__da); printf(" %lld", (long long)r.channel__dest); printf(" %lld", (long long)r.channel__tb); printf(" %lld", (long long)r.channel__len); printf(" %lld", (long long)r.channel__chcfg); printf(" %lld", (long long)r.channel__chitvl); printf(" %lld", (long long)r.channel__chext); printf(" %lld", (long long)r.channel__header); printf(" %lld", (long long)r.channel__vc__chan); printf(" %lld", (long long)r.channel__index); printf(" %lld", (long long)r.channel__vc__chan__info__default_dma_req_no); printf(" %lld", (long long)r.channel__chctrl); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
