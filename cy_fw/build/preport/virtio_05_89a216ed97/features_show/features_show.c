#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t _d__features;
  int64_t buf;
  int64_t _d;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_features_show;
St_features_show features_show(St_features_show s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in__d__features, int64_t in_buf, int64_t in__d, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_i_v0_0 = 0; int64_t lv_len_v0_1 = 0;  for(lv_i_v0_0 = 0; lv_i_v0_0 < sizeof(in__d__features)*8; lv_i_v0_0++)
		lv_len_v0_1 += in_ext_ret_1;int64_t lv_len_v1_2 = ((lv_len_v0_1) + (in_ext_ret_2));  s.ret ^= (((lv_len_v1_2)) ^ in_ret);
  return s;
}
