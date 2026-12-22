#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t eth__state;
  int64_t qdma;
  int64_t eth__dev;
  int64_t qdma__q_rx;
  int64_t qdma__q_tx_irq;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_airoha_qdma_cleanup;
St_airoha_qdma_cleanup airoha_qdma_cleanup(St_airoha_qdma_cleanup s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_eth__state, int64_t in_qdma, int64_t in_eth__dev, int64_t in_qdma__q_rx, int64_t in_qdma__q_tx_irq, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_i_v0_0 = 0;  if (in_ext_ret_0) {int64_t lv_status_v0_1 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_ext_ret_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret); } for(lv_i_v0_0 = 0; lv_i_v0_0 < in_ext_ret_2; lv_i_v0_0++) {
		if(!in_qdma__q_rx[lv_i_v0_0].ndesc)
			continue;

		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		if(in_qdma__q_rx[lv_i_v0_0].page_pool) {
			s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
			in_qdma__q_rx[lv_i_v0_0].page_pool = 0;
		}
	} for(lv_i_v0_0 = 0; lv_i_v0_0 < in_ext_ret_3; lv_i_v0_0++) {
		if(!in_qdma__q_tx_irq[lv_i_v0_0].size)
			continue;

		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
	}
  return s;
}
