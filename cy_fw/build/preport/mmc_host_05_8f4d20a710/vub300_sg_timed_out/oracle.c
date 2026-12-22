#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "vub300_sg_timed_out.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "vub300_sg_timed_out") == 0 && n == 18) {
      St_vub300_sg_timed_out s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.t__usb_timed_out = a[5];
      s.t__sg_request = a[6];
      s.t__command_out_urb = a[7];
      s.t__command_res_urb = a[8];
      St_vub300_sg_timed_out r = vub300_sg_timed_out(s, a[9], a[10], a[11], a[12], a[13], a[14], a[15], a[16], a[17]);
      printf("ok 9"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.t__usb_timed_out); printf(" %lld", (long long)r.t__sg_request); printf(" %lld", (long long)r.t__command_out_urb); printf(" %lld", (long long)r.t__command_res_urb); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
