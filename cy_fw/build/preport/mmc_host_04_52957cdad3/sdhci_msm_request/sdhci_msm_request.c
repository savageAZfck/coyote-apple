#include <stdint.h>
#define MMC_CAP2_CRYPTO 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t mmc__caps2;
  int64_t mmc;
  int64_t mrq;
} St_sdhci_msm_request;
St_sdhci_msm_request sdhci_msm_request(St_sdhci_msm_request s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_mmc__caps2, int64_t in_mmc, int64_t in_mrq) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (in_mmc__caps2 & MMC_CAP2_CRYPTO) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
