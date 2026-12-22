#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t msm_host__dev;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_sdhci_msm_set_pincfg;
St_sdhci_msm_set_pincfg sdhci_msm_set_pincfg(St_sdhci_msm_set_pincfg s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_msm_host__dev, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t level) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; int64_t ret; if (level) { ret = in_ext_ret_0;  } else { ret = in_ext_ret_1;  } s.ret ^= (((ret)) ^ in_ret);
  return s;
}
