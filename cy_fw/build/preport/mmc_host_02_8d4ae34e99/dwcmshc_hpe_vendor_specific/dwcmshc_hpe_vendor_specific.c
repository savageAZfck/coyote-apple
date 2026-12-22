#include <stdint.h>
#define AT_CTRL_AT_EN 0
#define AT_CTRL_POST_CHANGE_DLY 0
#define AT_CTRL_POST_CHANGE_DLY_MASK 0
#define AT_CTRL_PRE_CHANGE_DLY_MASK 0
#define AT_CTRL_SWIN_TH_EN 0
#define AT_CTRL_SWIN_TH_VAL_MASK 0
#define AT_CTRL_TUNE_CLK_STOP_EN 0
#define DWCMSHC_HOST_CTRL3_CMD_CONFLICT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host;
  int64_t host__vendor_specific_area1;
  int64_t ext_ret_0;
} St_dwcmshc_hpe_vendor_specific;
St_dwcmshc_hpe_vendor_specific dwcmshc_hpe_vendor_specific(St_dwcmshc_hpe_vendor_specific s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host, int64_t in_host__vendor_specific_area1, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_atctrl_v0_0 = 0; int64_t lv_extra_v0_1 = 0; int64_t lv_extra_v1_2 = (in_ext_ret_0); int64_t lv_extra_v2_3 = ((lv_extra_v1_2) & (~DWCMSHC_HOST_CTRL3_CMD_CONFLICT));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_atctrl_v1_4 = (AT_CTRL_AT_EN | AT_CTRL_SWIN_TH_EN | AT_CTRL_TUNE_CLK_STOP_EN |
		((3) & (AT_CTRL_PRE_CHANGE_DLY_MASK) ) |
		((AT_CTRL_POST_CHANGE_DLY) & (AT_CTRL_POST_CHANGE_DLY_MASK) ) |
		((2) & (AT_CTRL_SWIN_TH_VAL_MASK) ));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
