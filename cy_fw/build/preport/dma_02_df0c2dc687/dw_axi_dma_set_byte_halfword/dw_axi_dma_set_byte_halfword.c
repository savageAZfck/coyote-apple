#include <stdint.h>
#define DMAC_APB_BYTE_WR_CH_EN 0
#define DMAC_APB_HALFWORD_WR_CH_EN 0
#define DWAXIDMAC_TRANS_WIDTH_16 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__chip__apb_regs;
  int64_t chan__chip__dev;
  int64_t chan__config;
  int64_t chan__id;
  int64_t ext_ret_0;
  int64_t mmio_in_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
} St_dw_axi_dma_set_byte_halfword;
St_dw_axi_dma_set_byte_halfword dw_axi_dma_set_byte_halfword(St_dw_axi_dma_set_byte_halfword s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__chip__apb_regs, int64_t in_chan__chip__dev, int64_t in_chan__config, int64_t in_chan__id, int64_t in_ext_ret_0, int64_t in_mmio_in_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t set) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_offset_v0_0 = DMAC_APB_BYTE_WR_CH_EN; int64_t lv_reg_width_v0_1 = 0; int64_t lv_val_v0_2 = 0;  if (!in_chan__chip__apb_regs) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_reg_width_v1_3 = (in_ext_ret_0);  if (lv_reg_width_v1_3 == DWAXIDMAC_TRANS_WIDTH_16) {int64_t lv_offset_v1_4 = (DMAC_APB_HALFWORD_WR_CH_EN);   } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_val_v1_5 = (in_mmio_in_0);  if (set) {int64_t lv_val_v2_6 = ((lv_val_v1_5) | ((1 << (in_chan__id))));   } else {int64_t lv_val_v3_7 = ((lv_val_v2_6) & (~(1 << (in_chan__id))));   } s.mmio_out_0 ^= (((lv_val_v3_7)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  }
  return s;
}
