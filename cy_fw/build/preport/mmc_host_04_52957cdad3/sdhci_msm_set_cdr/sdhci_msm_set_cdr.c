#include <stdint.h>
#define CORE_CDR_EN 0
#define CORE_CDR_EXT_EN 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host__ioaddr;
  int64_t host__core_dll_config;
  int64_t ext_ret_0;
} St_sdhci_msm_set_cdr;
St_sdhci_msm_set_cdr sdhci_msm_set_cdr(St_sdhci_msm_set_cdr s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host__ioaddr, int64_t in_host__core_dll_config, int64_t in_ext_ret_0, int64_t enable) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_config_v0_0 = 0; int64_t lv_oldconfig_v0_1 = in_ext_ret_0; int64_t lv_config_v1_2 = (lv_oldconfig_v0_1);  if (enable) {int64_t lv_config_v2_3 = ((lv_config_v1_2) | (CORE_CDR_EN)); int64_t lv_config_v3_4 = ((lv_config_v2_3) & (~CORE_CDR_EXT_EN));   } else {int64_t lv_config_v4_5 = ((lv_config_v3_4) & (~CORE_CDR_EN)); int64_t lv_config_v5_6 = ((lv_config_v4_5) | (CORE_CDR_EXT_EN));   } if (lv_config_v5_6 != lv_oldconfig_v0_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
