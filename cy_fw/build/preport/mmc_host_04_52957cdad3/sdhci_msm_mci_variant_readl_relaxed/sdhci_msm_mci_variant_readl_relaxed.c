#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host__core_mem;
  int64_t ext_ret_0;
} St_sdhci_msm_mci_variant_readl_relaxed;
St_sdhci_msm_mci_variant_readl_relaxed sdhci_msm_mci_variant_readl_relaxed(St_sdhci_msm_mci_variant_readl_relaxed s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host__core_mem, int64_t in_ext_ret_0, int64_t offset) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; s.ret ^= (((in_ext_ret_0)) ^ in_ret);
  return s;
}
