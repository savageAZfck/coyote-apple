#include <stdint.h>
#define CORE_HC_MCLK_SEL_DFLT 0
#define CORE_HC_MCLK_SEL_MASK 0
#define CORE_HC_SELECT_IN_EN 0
#define CORE_HC_SELECT_IN_MASK 0
#define CORE_PWRSAVE_DLL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host__use_cdclp533;
  int64_t host__ioaddr;
  int64_t host__core_vendor_spec3;
  int64_t host__core_vendor_spec;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_msm_hc_select_default;
St_msm_hc_select_default msm_hc_select_default(St_msm_hc_select_default s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host__use_cdclp533, int64_t in_host__ioaddr, int64_t in_host__core_vendor_spec3, int64_t in_host__core_vendor_spec, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_config_v0_0 = 0;  ; if (!in_host__use_cdclp533) {int64_t lv_config_v1_1 = (in_ext_ret_0); int64_t lv_config_v2_2 = ((lv_config_v1_1) & (~CORE_PWRSAVE_DLL));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_config_v3_3 = (in_ext_ret_1); int64_t lv_config_v4_4 = ((lv_config_v3_3) & (~CORE_HC_MCLK_SEL_MASK)); int64_t lv_config_v5_5 = ((lv_config_v4_4) | (CORE_HC_MCLK_SEL_DFLT));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_config_v6_6 = (in_ext_ret_2); int64_t lv_config_v7_7 = ((lv_config_v6_6) & (~CORE_HC_SELECT_IN_EN)); int64_t lv_config_v8_8 = ((lv_config_v7_7) & (~CORE_HC_SELECT_IN_MASK));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.barrier_seq ^= (((in_barrier_seq + 1)) ^ in_barrier_seq); 
  return s;
}
