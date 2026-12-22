#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "max3421_transfer_out_done.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "max3421_transfer_out_done") == 0 && n == 24) {
      St_max3421_transfer_out_done s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.urb__actual_length = a[5];
      s.hcd__curr_len = a[6];
      s.urb__transfer_buffer_length = a[7];
      s.urb__transfer_flags = a[8];
      s.urb__dev = a[9];
      s.urb__pipe = a[10];
      s.ext_ret_0 = a[11];
      St_max3421_transfer_out_done r = max3421_transfer_out_done(s, a[12], a[13], a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23]);
      printf("ok 12"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.urb__actual_length); printf(" %lld", (long long)r.hcd__curr_len); printf(" %lld", (long long)r.urb__transfer_buffer_length); printf(" %lld", (long long)r.urb__transfer_flags); printf(" %lld", (long long)r.urb__dev); printf(" %lld", (long long)r.urb__pipe); printf(" %lld", (long long)r.ext_ret_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
