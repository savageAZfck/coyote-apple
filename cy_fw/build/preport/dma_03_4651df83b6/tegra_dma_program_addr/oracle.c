#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "tegra_dma_program_addr.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "tegra_dma_program_addr") == 0 && n == 28) {
      St_tegra_dma_program_addr s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.tdc = a[5];
      s.tdc__regs__src = a[6];
      s.sg_req__src = a[7];
      s.tdc__regs__dst = a[8];
      s.sg_req__dst = a[9];
      s.tdc__tdma__chip_data__addr_bits = a[10];
      s.tdc__regs__src_high = a[11];
      s.tdc__regs__dst_high = a[12];
      s.tdc__regs__high_addr = a[13];
      St_tegra_dma_program_addr r = tegra_dma_program_addr(s, a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22], a[23], a[24], a[25], a[26], a[27]);
      printf("ok 14"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.tdc); printf(" %lld", (long long)r.tdc__regs__src); printf(" %lld", (long long)r.sg_req__src); printf(" %lld", (long long)r.tdc__regs__dst); printf(" %lld", (long long)r.sg_req__dst); printf(" %lld", (long long)r.tdc__tdma__chip_data__addr_bits); printf(" %lld", (long long)r.tdc__regs__src_high); printf(" %lld", (long long)r.tdc__regs__dst_high); printf(" %lld", (long long)r.tdc__regs__high_addr); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
