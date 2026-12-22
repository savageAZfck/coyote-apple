#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "ehci_brcm_resume.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "ehci_brcm_resume") == 0 && n == 18) {
      St_ehci_brcm_resume s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.dev__clk = a[5];
      s.dev = a[6];
      s.dev__regs__brcm_insnreg = a[7];
      s.ext_ret_0 = a[8];
      St_ehci_brcm_resume r = ehci_brcm_resume(s, a[9], a[10], a[11], a[12], a[13], a[14], a[15], a[16], a[17]);
      printf("ok 9"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.dev__clk); printf(" %lld", (long long)r.dev); printf(" %lld", (long long)r.dev__regs__brcm_insnreg); printf(" %lld", (long long)r.ext_ret_0); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
