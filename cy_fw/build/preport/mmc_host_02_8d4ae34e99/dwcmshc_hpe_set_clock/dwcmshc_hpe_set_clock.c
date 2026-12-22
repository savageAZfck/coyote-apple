#include <stdint.h>
#define SDHCI_DIVIDER_SHIFT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host__mmc__actual_clock;
  int64_t host;
  int64_t ext_ret_0;
} St_dwcmshc_hpe_set_clock;
St_dwcmshc_hpe_set_clock dwcmshc_hpe_set_clock(St_dwcmshc_hpe_set_clock s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host__mmc__actual_clock, int64_t in_host, int64_t in_ext_ret_0, int64_t clock) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_clk_v0_0 = 0;  s.host__mmc__actual_clock ^= (((0)) ^ in_host__mmc__actual_clock); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (clock == 0) { s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_clk_v1_1 = (in_ext_ret_0);  if (in_host__mmc__actual_clock == 200000000) {int64_t lv_clk_v2_2 = ((lv_clk_v1_1) | ((1 << SDHCI_DIVIDER_SHIFT)));   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
