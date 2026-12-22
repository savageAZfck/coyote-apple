#include <stdint.h>
#define CQHCI_ENABLE 0
#define CQHCI_SSC1_CIT_MASK 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t mmc;
  int64_t mmc__vendor_specific_area2;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_rk35xx_sdhci_cqe_pre_enable;
St_rk35xx_sdhci_cqe_pre_enable rk35xx_sdhci_cqe_pre_enable(St_rk35xx_sdhci_cqe_pre_enable s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_mmc, int64_t in_mmc__vendor_specific_area2, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ;int64_t lv_reg_v0_0 = 0; int64_t lv_reg_v1_1 = (in_ext_ret_0); int64_t lv_reg_v2_2 = ((lv_reg_v1_1 & ~CQHCI_SSC1_CIT_MASK) | 0x0100);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_reg_v3_3 = (in_ext_ret_1); int64_t lv_reg_v4_4 = ((lv_reg_v3_3) | (CQHCI_ENABLE));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
