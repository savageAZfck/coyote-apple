#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "xhci_stream_id_show.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "xhci_stream_id_show") == 0 && n == 16) {
      St_xhci_stream_id_show s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.s__stream_info = a[5];
      s.s__stream_id = a[6];
      s.s__stream_info__num_streams = a[7];
      St_xhci_stream_id_show r = xhci_stream_id_show(s, a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15]);
      printf("ok 8"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.s__stream_info); printf(" %lld", (long long)r.s__stream_id); printf(" %lld", (long long)r.s__stream_info__num_streams); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
