#include <stdint.h>
#define SDHCI_INT_RESPONSE 0
#define SDHCI_USE_64_BIT_DMA 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t mmc__flags;
  int64_t mmc__desc_sz;
  int64_t mmc__lock;
  int64_t mmc;
  int64_t ext_ret_0;
} St_sdhci_msm_cqe_disable;
St_sdhci_msm_cqe_disable sdhci_msm_cqe_disable(St_sdhci_msm_cqe_disable s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_mmc__flags, int64_t in_mmc__desc_sz, int64_t in_mmc__lock, int64_t in_mmc, int64_t in_ext_ret_0, int64_t recovery) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_flags_v0_0 = 0; int64_t lv_ctrl_v0_1 = 0;  if (in_mmc__flags & SDHCI_USE_64_BIT_DMA) { s.mmc__desc_sz ^= (((16)) ^ in_mmc__desc_sz);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_ctrl_v1_2 = (in_ext_ret_0); int64_t lv_ctrl_v2_3 = ((lv_ctrl_v1_2) | (SDHCI_INT_RESPONSE));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
