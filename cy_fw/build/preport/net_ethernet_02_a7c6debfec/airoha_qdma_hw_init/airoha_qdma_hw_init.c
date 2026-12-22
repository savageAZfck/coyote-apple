#include <stdint.h>
#define TX_RING_IRQ_BLOCKING_MAP_MASK 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t qdma__irq_banks;
  int64_t qdma;
  int64_t qdma__q_tx;
  int64_t qdma__q_rx;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
  int64_t ext_ret_6;
  int64_t ext_ret_7;
  int64_t ext_ret_8;
  int64_t ext_ret_9;
  int64_t ext_ret_10;
  int64_t ext_ret_11;
  int64_t ext_ret_12;
  int64_t ext_ret_13;
  int64_t ext_ret_14;
  int64_t ext_ret_15;
} St_airoha_qdma_hw_init;
St_airoha_qdma_hw_init airoha_qdma_hw_init(St_airoha_qdma_hw_init s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_qdma__irq_banks, int64_t in_qdma, int64_t in_qdma__q_tx, int64_t in_qdma__q_rx, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5, int64_t in_ext_ret_6, int64_t in_ext_ret_7, int64_t in_ext_ret_8, int64_t in_ext_ret_9, int64_t in_ext_ret_10, int64_t in_ext_ret_11, int64_t in_ext_ret_12, int64_t in_ext_ret_13, int64_t in_ext_ret_14, int64_t in_ext_ret_15) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_i_v0_0 = 0;  for(lv_i_v0_0 = 0; lv_i_v0_0 < in_ext_ret_0; lv_i_v0_0++) {
		/* clear pending irqs */
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		/* setup rx irqs */
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
	} s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); for(lv_i_v0_0 = 0; lv_i_v0_0 < in_ext_ret_10; lv_i_v0_0++) {
		if(!in_qdma__q_tx[lv_i_v0_0].ndesc)
			continue;

		if(TX_RING_IRQ_BLOCKING_MAP_MASK & (1 << (lv_i_v0_0)))
			s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		else
			in_ext_ret_13;
	} s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); for(lv_i_v0_0 = 0; lv_i_v0_0 < in_ext_ret_14; lv_i_v0_0++) {
		if(!in_qdma__q_rx[lv_i_v0_0].ndesc)
			continue;

		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
	} s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);
  return s;
}
