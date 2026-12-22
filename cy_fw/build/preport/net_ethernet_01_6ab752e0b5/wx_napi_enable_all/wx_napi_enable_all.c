#include <stdint.h>
#define DIM_CQ_PERIOD_MODE_START_FROM_CQE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t wx__num_q_vectors;
  int64_t wx__q_vector;
  int64_t q_vector__rx;
  int64_t q_vector__tx;
  int64_t q_vector__napi;
} St_wx_napi_enable_all;
St_wx_napi_enable_all wx_napi_enable_all(St_wx_napi_enable_all s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_wx__num_q_vectors, int64_t in_wx__q_vector, int64_t in_q_vector__rx, int64_t in_q_vector__tx, int64_t in_q_vector__napi) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_q_idx_v0_0 = 0;  for(lv_q_idx_v0_0 = 0; lv_q_idx_v0_0 < in_wx__num_q_vectors; lv_q_idx_v0_0++) {
		q_vector = in_wx__q_vector[lv_q_idx_v0_0];

		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		in_q_vector__rx.dim.mode = DIM_CQ_PERIOD_MODE_START_FROM_CQE;
		in_q_vector__tx.dim.mode = DIM_CQ_PERIOD_MODE_START_FROM_CQE;
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
	}
  return s;
}
