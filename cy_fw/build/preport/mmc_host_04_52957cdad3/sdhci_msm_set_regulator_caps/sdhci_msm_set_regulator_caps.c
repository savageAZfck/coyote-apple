#include <stdint.h>
#define CORE_1_8V_SUPPORT 0
#define CORE_3_0V_SUPPORT 0
#define CORE_IO_PAD_PWR_SWITCH 0
#define CORE_IO_PAD_PWR_SWITCH_EN 0
#define REQ_IO_HIGH 0
#define REQ_IO_LOW 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t msm_host__supply;
  int64_t msm_host;
  int64_t msm_host__curr_io_level;
  int64_t msm_host__ioaddr;
  int64_t msm_host__core_vendor_spec;
  int64_t msm_host__caps_0;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_sdhci_msm_set_regulator_caps;
St_sdhci_msm_set_regulator_caps sdhci_msm_set_regulator_caps(St_sdhci_msm_set_regulator_caps s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_msm_host__supply, int64_t in_msm_host, int64_t in_msm_host__curr_io_level, int64_t in_msm_host__ioaddr, int64_t in_msm_host__core_vendor_spec, int64_t in_msm_host__caps_0, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_caps_v0_0 = 0; int64_t lv_config_v0_1 = 0;  ; ; if (!((in_msm_host__supply.vqmmc) < 0)) { if (in_ext_ret_0) {int64_t lv_caps_v1_2 = ((lv_caps_v0_0) | (CORE_1_8V_SUPPORT));   } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_ext_ret_1) {int64_t lv_caps_v2_3 = ((lv_caps_v1_2) | (CORE_3_0V_SUPPORT));   } else { s.ret ^= (((in_ret)) ^ in_ret); } if (!lv_caps_v2_3) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret); } if (lv_caps_v2_3) {int64_t lv_io_level_v0_4 = in_msm_host__curr_io_level; int64_t lv_config_v1_5 = (in_ext_ret_2); int64_t lv_config_v2_6 = ((lv_config_v1_5) | (CORE_IO_PAD_PWR_SWITCH_EN));  if ((lv_io_level_v0_4 & REQ_IO_HIGH) && (lv_caps_v2_3 &	CORE_3_0V_SUPPORT)) {int64_t lv_config_v3_7 = ((lv_config_v2_6) & (~CORE_IO_PAD_PWR_SWITCH));   } else { if ((lv_io_level_v0_4 & REQ_IO_LOW) || (lv_caps_v2_3 & CORE_1_8V_SUPPORT)) {int64_t lv_config_v4_8 = ((lv_config_v3_7) | (CORE_IO_PAD_PWR_SWITCH));   } else { s.ret ^= (((in_ret)) ^ in_ret); } } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.msm_host__caps_0 ^= ((((in_msm_host__caps_0) | (lv_caps_v2_3))) ^ in_msm_host__caps_0); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
