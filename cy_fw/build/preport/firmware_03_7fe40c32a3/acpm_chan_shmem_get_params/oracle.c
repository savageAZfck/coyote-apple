#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "acpm_chan_shmem_get_params.c"
int main(void) {
  char fn[128];
  while (scanf("%127s", fn) == 1) {
    int n = 0; if (scanf("%d", &n) != 1) break;
    if (n < 0 || n > 256) break;
    int64_t a[256];
    for (int i = 0; i < n; i++) { long long v; if (scanf("%lld", &v) != 1) return 2; a[i] = (int64_t)v; }
    if (strcmp(fn, "acpm_chan_shmem_get_params") == 0 && n == 74) {
      St_acpm_chan_shmem_get_params s;
      s.barrier_seq = a[0];
      s.doorbell_seq = a[1];
      s.desc_seq = a[2];
      s.log_seq = a[3];
      s.ret = a[4];
      s.achan__mlen = a[5];
      s.chan_shmem__mlen = a[6];
      s.achan__poll_completion = a[7];
      s.chan_shmem__poll_completion = a[8];
      s.achan__id = a[9];
      s.chan_shmem__id = a[10];
      s.achan__qlen = a[11];
      s.chan_shmem__qlen = a[12];
      s.achan__tx__base = a[13];
      s.achan = a[14];
      s.chan_shmem__rx_base = a[15];
      s.achan__tx__rear = a[16];
      s.chan_shmem__rx_rear = a[17];
      s.achan__tx__front = a[18];
      s.chan_shmem__rx_front = a[19];
      s.achan__rx__base = a[20];
      s.chan_shmem__tx_base = a[21];
      s.achan__rx__rear = a[22];
      s.chan_shmem__tx_rear = a[23];
      s.achan__rx__front = a[24];
      s.chan_shmem__tx_front = a[25];
      s.achan__acpm__dev = a[26];
      s.mmio_in_0 = a[27];
      s.mmio_in_1 = a[28];
      s.mmio_in_2 = a[29];
      s.mmio_in_3 = a[30];
      s.mmio_in_4 = a[31];
      s.mmio_in_5 = a[32];
      s.mmio_in_6 = a[33];
      s.mmio_in_7 = a[34];
      s.mmio_in_8 = a[35];
      s.mmio_in_9 = a[36];
      St_acpm_chan_shmem_get_params r = acpm_chan_shmem_get_params(s, a[37], a[38], a[39], a[40], a[41], a[42], a[43], a[44], a[45], a[46], a[47], a[48], a[49], a[50], a[51], a[52], a[53], a[54], a[55], a[56], a[57], a[58], a[59], a[60], a[61], a[62], a[63], a[64], a[65], a[66], a[67], a[68], a[69], a[70], a[71], a[72], a[73]);
      printf("ok 37"); printf(" %lld", (long long)r.barrier_seq); printf(" %lld", (long long)r.doorbell_seq); printf(" %lld", (long long)r.desc_seq); printf(" %lld", (long long)r.log_seq); printf(" %lld", (long long)r.ret); printf(" %lld", (long long)r.achan__mlen); printf(" %lld", (long long)r.chan_shmem__mlen); printf(" %lld", (long long)r.achan__poll_completion); printf(" %lld", (long long)r.chan_shmem__poll_completion); printf(" %lld", (long long)r.achan__id); printf(" %lld", (long long)r.chan_shmem__id); printf(" %lld", (long long)r.achan__qlen); printf(" %lld", (long long)r.chan_shmem__qlen); printf(" %lld", (long long)r.achan__tx__base); printf(" %lld", (long long)r.achan); printf(" %lld", (long long)r.chan_shmem__rx_base); printf(" %lld", (long long)r.achan__tx__rear); printf(" %lld", (long long)r.chan_shmem__rx_rear); printf(" %lld", (long long)r.achan__tx__front); printf(" %lld", (long long)r.chan_shmem__rx_front); printf(" %lld", (long long)r.achan__rx__base); printf(" %lld", (long long)r.chan_shmem__tx_base); printf(" %lld", (long long)r.achan__rx__rear); printf(" %lld", (long long)r.chan_shmem__tx_rear); printf(" %lld", (long long)r.achan__rx__front); printf(" %lld", (long long)r.chan_shmem__tx_front); printf(" %lld", (long long)r.achan__acpm__dev); printf(" %lld", (long long)r.mmio_in_0); printf(" %lld", (long long)r.mmio_in_1); printf(" %lld", (long long)r.mmio_in_2); printf(" %lld", (long long)r.mmio_in_3); printf(" %lld", (long long)r.mmio_in_4); printf(" %lld", (long long)r.mmio_in_5); printf(" %lld", (long long)r.mmio_in_6); printf(" %lld", (long long)r.mmio_in_7); printf(" %lld", (long long)r.mmio_in_8); printf(" %lld", (long long)r.mmio_in_9); printf("\n"); fflush(stdout);
    } else { printf("err bad-fn-or-arity\n"); fflush(stdout); }
  }
  return 0;
}
