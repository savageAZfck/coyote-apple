#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t q_vector__adaptive_itr;
  int64_t q_vector__rx;
  int64_t q_vector__tx;
  int64_t q_vector__itr;
  int64_t q_vector__pdev__is_virtfn;
  int64_t q_vector;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_wx_set_itr;
St_wx_set_itr wx_set_itr(St_wx_set_itr s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_q_vector__adaptive_itr, int64_t in_q_vector__rx, int64_t in_q_vector__tx, int64_t in_q_vector__itr, int64_t in_q_vector__pdev__is_virtfn, int64_t in_q_vector, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_new_itr_v0_0 = 0;  if (!in_q_vector__adaptive_itr) { s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_new_itr_v1_1 = (in_ext_ret_0); int64_t lv_new_itr_v2_2 = ((lv_new_itr_v1_1) << (2));  if (lv_new_itr_v2_2 != in_q_vector__itr) { s.q_vector__itr ^= (((lv_new_itr_v2_2)) ^ in_q_vector__itr); if (in_q_vector__pdev__is_virtfn) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { in_ext_ret_1;  } } else { s.ret ^= (((in_ret)) ^ in_ret); } }
  return s;
}
