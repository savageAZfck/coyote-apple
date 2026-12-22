#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "airoha_dev_open.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "airoha_dev_open") == 0 && n == 42) {
      St_airoha_dev_open s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.netdev__mtu = a[5];
      s.netdev = a[6];
      s.netdev__eth = a[7];
      s.netdev__id = a[8];
      s.netdev__users = a[9];
      s.ext_ret_0 = a[10];
      s.ext_ret_1 = a[11];
      s.ext_ret_2 = a[12];
      s.ext_ret_3 = a[13];
      s.ext_ret_4 = a[14];
      s.ext_ret_5 = a[15];
      s.ext_ret_6 = a[16];
      s.ext_ret_7 = a[17];
      s.ext_ret_8 = a[18];
      s.ext_ret_9 = a[19];
      s.ext_ret_10 = a[20];
      St_airoha_dev_open r = airoha_dev_open(s, a[21], a[22], a[23], a[24], a[25], a[26], a[27], a[28], a[29], a[30], a[31], a[32], a[33], a[34], a[35], a[36], a[37], a[38], a[39], a[40], a[41]);
      printf("ok 21"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.netdev__mtu); printf(" %lld", (long long)r.netdev); printf(" %lld", (long long)r.netdev__eth); printf(" %lld", (long long)r.netdev__id); printf(" %lld", (long long)r.netdev__users); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf(" %lld", (long long)r.ext_ret_3); printf(" %lld", (long long)r.ext_ret_4); printf(" %lld", (long long)r.ext_ret_5); printf(" %lld", (long long)r.ext_ret_6); printf(" %lld", (long long)r.ext_ret_7); printf(" %lld", (long long)r.ext_ret_8); printf(" %lld", (long long)r.ext_ret_9); printf(" %lld", (long long)r.ext_ret_10); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
