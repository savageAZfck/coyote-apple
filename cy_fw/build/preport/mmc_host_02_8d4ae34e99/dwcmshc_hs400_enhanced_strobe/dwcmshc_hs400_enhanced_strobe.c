#include <stdint.h>
#define DWCMSHC_EMMC_CONTROL 0
#define DWCMSHC_ENHANCED_STROBE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t mmc__vendor_specific_area1;
  int64_t mmc;
  int64_t ios__enhanced_strobe;
  int64_t ext_ret_0;
} St_dwcmshc_hs400_enhanced_strobe;
St_dwcmshc_hs400_enhanced_strobe dwcmshc_hs400_enhanced_strobe(St_dwcmshc_hs400_enhanced_strobe s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_mmc__vendor_specific_area1, int64_t in_mmc, int64_t in_ios__enhanced_strobe, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_vendor_v0_0 = 0;  ; ; ;int64_t lv_reg_v0_1 = in_mmc__vendor_specific_area1 + DWCMSHC_EMMC_CONTROL; int64_t lv_vendor_v1_2 = (in_ext_ret_0);  if (in_ios__enhanced_strobe) {int64_t lv_vendor_v2_3 = ((lv_vendor_v1_2) | (DWCMSHC_ENHANCED_STROBE));   } else {int64_t lv_vendor_v3_4 = ((lv_vendor_v2_3) & (~DWCMSHC_ENHANCED_STROBE));   } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
