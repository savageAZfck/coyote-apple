#include <stdint.h>
#define DMA_APB_HS_SEL_BIT_SIZE 0
#define DMA_APB_HS_SEL_MASK 0
#define UNUSED_CHANNEL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__apb_regs;
  int64_t chan__dev;
  int64_t chan__hw_handshake_num;
  int64_t chan__id;
  int64_t ext_ret_0;
} St_dw_axi_dma_set_hw_channel;
St_dw_axi_dma_set_hw_channel dw_axi_dma_set_hw_channel(St_dw_axi_dma_set_hw_channel s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__apb_regs, int64_t in_chan__dev, int64_t in_chan__hw_handshake_num, int64_t in_chan__id, int64_t in_ext_ret_0, int64_t set) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_reg_value_v0_0 = 0; int64_t lv_val_v0_1 = 0;  if (!in_chan__apb_regs) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { if (set) {int64_t lv_val_v1_2 = (in_chan__hw_handshake_num);   } else {int64_t lv_val_v2_3 = (UNUSED_CHANNEL);   }int64_t lv_reg_value_v1_4 = (in_ext_ret_0); int64_t lv_reg_value_v2_5 = ((lv_reg_value_v1_4) & (~(DMA_APB_HS_SEL_MASK <<
			(in_chan__id * DMA_APB_HS_SEL_BIT_SIZE)))); int64_t lv_reg_value_v3_6 = ((lv_reg_value_v2_5) | ((lv_val_v2_3 << (in_chan__id * DMA_APB_HS_SEL_BIT_SIZE))));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
