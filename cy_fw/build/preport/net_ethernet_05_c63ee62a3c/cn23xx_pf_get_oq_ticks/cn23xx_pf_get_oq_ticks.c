#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t oct;
  int64_t oct__pfvf_hsword;
  int64_t ext_ret_0;
} St_cn23xx_pf_get_oq_ticks;
St_cn23xx_pf_get_oq_ticks cn23xx_pf_get_oq_ticks(St_cn23xx_pf_get_oq_ticks s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_oct, int64_t in_oct__pfvf_hsword, int64_t in_ext_ret_0, int64_t time_intr_in_us) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_oqticks_per_us_v0_0 = in_ext_ret_0;  in_oct__pfvf_hsword.coproc_tics_per_us = lv_oqticks_per_us_v0_0;int64_t lv_oqticks_per_us_v1_1 = ((lv_oqticks_per_us_v0_0) * (1000)); int64_t lv_oqticks_per_us_v2_2 = ((lv_oqticks_per_us_v1_1) / (1024)); int64_t lv_oqticks_per_us_v3_3 = ((lv_oqticks_per_us_v2_2) * (time_intr_in_us)); int64_t lv_oqticks_per_us_v4_4 = ((lv_oqticks_per_us_v3_3) / (1000));  s.ret ^= (((lv_oqticks_per_us_v4_4)) ^ in_ret);
  return s;
}
