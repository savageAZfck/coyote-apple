#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "check_vendor_combination_bug.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "check_vendor_combination_bug") == 0 && n == 54) {
      St_check_vendor_combination_bug s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.pdev__vendor = a[5];
      s.pdev__device = a[6];
      s.ext_ret_0 = a[7];
      s.ext_ret_1 = a[8];
      s.ext_ret_2 = a[9];
      s.ext_ret_3 = a[10];
      s.ext_ret_4 = a[11];
      s.ext_ret_5 = a[12];
      s.ext_ret_6 = a[13];
      s.ext_ret_7 = a[14];
      s.ext_ret_8 = a[15];
      s.ext_ret_9 = a[16];
      s.ext_ret_10 = a[17];
      s.ext_ret_11 = a[18];
      s.ext_ret_12 = a[19];
      s.ext_ret_13 = a[20];
      s.ext_ret_14 = a[21];
      s.ext_ret_15 = a[22];
      s.ext_ret_16 = a[23];
      s.ext_ret_17 = a[24];
      s.ext_ret_18 = a[25];
      s.ext_ret_19 = a[26];
      St_check_vendor_combination_bug r = check_vendor_combination_bug(s, a[27], a[28], a[29], a[30], a[31], a[32], a[33], a[34], a[35], a[36], a[37], a[38], a[39], a[40], a[41], a[42], a[43], a[44], a[45], a[46], a[47], a[48], a[49], a[50], a[51], a[52], a[53]);
      printf("ok 27"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.pdev__vendor); printf(" %lld", (long long)r.pdev__device); printf(" %lld", (long long)r.ext_ret_0); printf(" %lld", (long long)r.ext_ret_1); printf(" %lld", (long long)r.ext_ret_2); printf(" %lld", (long long)r.ext_ret_3); printf(" %lld", (long long)r.ext_ret_4); printf(" %lld", (long long)r.ext_ret_5); printf(" %lld", (long long)r.ext_ret_6); printf(" %lld", (long long)r.ext_ret_7); printf(" %lld", (long long)r.ext_ret_8); printf(" %lld", (long long)r.ext_ret_9); printf(" %lld", (long long)r.ext_ret_10); printf(" %lld", (long long)r.ext_ret_11); printf(" %lld", (long long)r.ext_ret_12); printf(" %lld", (long long)r.ext_ret_13); printf(" %lld", (long long)r.ext_ret_14); printf(" %lld", (long long)r.ext_ret_15); printf(" %lld", (long long)r.ext_ret_16); printf(" %lld", (long long)r.ext_ret_17); printf(" %lld", (long long)r.ext_ret_18); printf(" %lld", (long long)r.ext_ret_19); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
