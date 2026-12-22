#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "__do_poll.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "__do_poll") == 0 && n == 28) {
      St___do_poll s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.vub300__inactivity_timer = a[5];
      s.vub300__irqpoll_complete = a[6];
      s.vub300 = a[7];
      s.vub300__usb_transport_fail = a[8];
      s.vub300__usb_timed_out = a[9];
      s.vub300__command_out_urb = a[10];
      s.vub300__command_res_urb = a[11];
      s.ext_ret_0 = a[12];
      s.ext_ret_1 = a[13];
      St___do_poll r = __do_poll(s, a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27]);
      printf("ok 14"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.vub300__inactivity_timer); printf(" %lld", (long long)r.vub300__irqpoll_complete); printf(" %lld", (long long)r.vub300); printf(" %lld", (long long)r.vub300__usb_transport_fail); printf(" %lld", (long long)r.vub300__usb_timed_out); printf(" %lld", (long long)r.vub300__command_out_urb); printf(" %lld", (long long)r.vub300__command_res_urb); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
