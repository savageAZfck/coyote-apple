#include <stdint.h>
#define INT_TX_MASK 0
#define IRQ_HANDLED 0
#define IRQ_NONE 0
#define RX_DONE_HIGH_INT_MASK 0
#define RX_DONE_LOW_INT_MASK 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev_instance__irqmask;
  int64_t dev_instance;
  int64_t dev_instance__eth__state;
  int64_t dev_instance__q_rx;
  int64_t dev_instance__q_tx_irq;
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
} St_airoha_irq_handler;
St_airoha_irq_handler airoha_irq_handler(St_airoha_irq_handler s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev_instance__irqmask, int64_t in_dev_instance, int64_t in_dev_instance__eth__state, int64_t in_dev_instance__q_rx, int64_t in_dev_instance__q_tx_irq, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5, int64_t in_ext_ret_6, int64_t in_ext_ret_7, int64_t in_ext_ret_8, int64_t in_ext_ret_9, int64_t irq) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_rx_intr_mask_v0_0 = 0; int64_t lv_rx_intr1_v0_1 = 0; int64_t lv_rx_intr2_v0_2 = 0;  int64_t intr[in_ext_ret_0];int64_t lv_i_v0_3 = 0;  for(lv_i_v0_3 = 0; lv_i_v0_3 < in_ext_ret_1; lv_i_v0_3++) {
		intr[lv_i_v0_3] = in_ext_ret_3;
		intr[lv_i_v0_3] &= in_dev_instance__irqmask[lv_i_v0_3];
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
	} if (!in_ext_ret_5) { s.ret ^= (((IRQ_NONE)) ^ in_ret); } else {int64_t lv_rx_intr1_v1_4 = (intr[1] & RX_DONE_LOW_INT_MASK);  if (lv_rx_intr1_v1_4) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_rx_intr_mask_v1_5 = ((lv_rx_intr_mask_v0_0) | (lv_rx_intr1_v1_4));   } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_rx_intr2_v1_6 = (intr[2] & RX_DONE_HIGH_INT_MASK);  if (lv_rx_intr2_v1_6) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_rx_intr_mask_v2_7 = ((lv_rx_intr_mask_v1_5) | ((lv_rx_intr2_v1_6 << 16)));   } else { s.ret ^= (((in_ret)) ^ in_ret); } for(lv_i_v0_3 = 0; lv_rx_intr_mask_v2_7 && lv_i_v0_3 < in_ext_ret_6; lv_i_v0_3++) {
		if(!in_dev_instance__q_rx[lv_i_v0_3].ndesc)
			continue;

		if(lv_rx_intr_mask_v2_7 & (1 << (lv_i_v0_3)))
			s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
	} if (intr[0] & INT_TX_MASK) { for(lv_i_v0_3 = 0; lv_i_v0_3 < in_ext_ret_7; lv_i_v0_3++) {
			if(!(intr[0] & in_ext_ret_8))
				continue;

			s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
			s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		} } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((IRQ_HANDLED)) ^ in_ret); }
  return s;
}
