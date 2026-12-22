#include <stdint.h>
#define CMUX_SHIFT_PHASE_MASK 0
#define CMUX_SHIFT_PHASE_SHIFT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host__clock;
  int64_t host__ioaddr;
  int64_t host__core_dll_config;
  int64_t ext_ret_0;
} St_msm_cm_dll_set_freq;
St_msm_cm_dll_set_freq msm_cm_dll_set_freq(St_msm_cm_dll_set_freq s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host__clock, int64_t in_host__ioaddr, int64_t in_host__core_dll_config, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_mclk_freq_v0_0 = 0; int64_t lv_config_v0_1 = 0;  ; if (in_host__clock <= 112000000) {int64_t lv_mclk_freq_v1_2 = (0);   } else { if (in_host__clock <= 125000000) {int64_t lv_mclk_freq_v2_3 = (1);   } else { if (in_host__clock <= 137000000) {int64_t lv_mclk_freq_v3_4 = (2);   } else { if (in_host__clock <= 150000000) {int64_t lv_mclk_freq_v4_5 = (3);   } else { if (in_host__clock <= 162000000) {int64_t lv_mclk_freq_v5_6 = (4);   } else { if (in_host__clock <= 175000000) {int64_t lv_mclk_freq_v6_7 = (5);   } else { if (in_host__clock <= 187000000) {int64_t lv_mclk_freq_v7_8 = (6);   } else { if (in_host__clock <= 200000000) {int64_t lv_mclk_freq_v8_9 = (7);   } else { s.ret ^= (((in_ret)) ^ in_ret); } } } } } } } }int64_t lv_config_v1_10 = (in_ext_ret_0); int64_t lv_config_v2_11 = ((lv_config_v1_10) & (~CMUX_SHIFT_PHASE_MASK)); int64_t lv_config_v3_12 = ((lv_config_v2_11) | (lv_mclk_freq_v8_9 << CMUX_SHIFT_PHASE_SHIFT));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
