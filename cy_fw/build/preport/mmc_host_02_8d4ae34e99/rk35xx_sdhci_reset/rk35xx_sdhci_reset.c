#include <stdint.h>
#define MMC_CAP2_CQE 0
#define SDHCI_RESET_ALL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host;
  int64_t host__mmc__caps2;
  int64_t host__mmc;
  int64_t host__reset;
  int64_t ext_ret_0;
} St_rk35xx_sdhci_reset;
St_rk35xx_sdhci_reset rk35xx_sdhci_reset(St_rk35xx_sdhci_reset s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host, int64_t in_host__mmc__caps2, int64_t in_host__mmc, int64_t in_host__reset, int64_t in_ext_ret_0, int64_t mask) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ;int64_t lv_extra_v0_0 = in_ext_ret_0;  if ((in_host__mmc__caps2 & MMC_CAP2_CQE) && (mask & SDHCI_RESET_ALL)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (mask & SDHCI_RESET_ALL && in_host__reset) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
