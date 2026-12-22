#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "vub300_usb_bulk_msg_completion.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "vub300_usb_bulk_msg_completion") == 0 && n == 12) {
      St_vub300_usb_bulk_msg_completion s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.urb__context = a[5];
      St_vub300_usb_bulk_msg_completion r = vub300_usb_bulk_msg_completion(s, a[6], a[7], a[8], a[9], a[10], a[11]);
      printf("ok 6"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.urb__context); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
