#include <stdint.h>
#define WX_AML_MAX_EITR 0
#define WX_EM_MAX_EITR 0
#define WX_PX_ITR_CNT_WDIS 0
#define WX_SP_MAX_EITR 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t q_vector__v_idx;
  int64_t q_vector__mac;
  int64_t q_vector__itr;
  int64_t q_vector;
  int64_t ext_ret_0;
} St_wx_write_eitr;
St_wx_write_eitr wx_write_eitr(St_wx_write_eitr s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_q_vector__v_idx, int64_t in_q_vector__mac, int64_t in_q_vector__itr, int64_t in_q_vector, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_v_idx_v0_0 = in_q_vector__v_idx; int64_t lv_itr_reg_v0_1 = 0;  if (((in_q_vector__mac.type) == (wx_mac_sp))) {int64_t lv_itr_reg_v1_2 = (in_q_vector__itr & WX_SP_MAX_EITR);   } else { if (((in_q_vector__mac.type) == (wx_mac_aml))) {int64_t lv_itr_reg_v2_3 = ((in_q_vector__itr >> 3) & WX_AML_MAX_EITR);   } else { if (((in_q_vector__mac.type) == (wx_mac_aml40))) {int64_t lv_itr_reg_v3_4 = ((in_q_vector__itr >> 3) & WX_AML_MAX_EITR);   } else {int64_t lv_itr_reg_v4_5 = (in_q_vector__itr & WX_EM_MAX_EITR);   } } }int64_t lv_itr_reg_v5_6 = ((lv_itr_reg_v4_5) | (WX_PX_ITR_CNT_WDIS));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
