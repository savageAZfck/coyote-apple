#include <stdint.h>
#define CH_CTL_H_ARLEN_EN 0
#define CH_CTL_H_ARLEN_POS 0
#define CH_CTL_H_AWLEN_EN 0
#define CH_CTL_H_AWLEN_POS 0
#define CH_CTL_H_LLI_VALID 0
#define CH_CTL_L_DST_INC_POS 0
#define CH_CTL_L_DST_MSIZE_POS 0
#define CH_CTL_L_DST_WIDTH_POS 0
#define CH_CTL_L_SRC_INC_POS 0
#define CH_CTL_L_SRC_MSIZE_POS 0
#define CH_CTL_L_SRC_WIDTH_POS 0
#define DMA_DEV_TO_MEM 0
#define DMA_MEM_TO_DEV 0
#define DWAXIDMAC_BURST_TRANS_LEN_4 0
#define DWAXIDMAC_CH_CTL_L_INC 0
#define DWAXIDMAC_CH_CTL_L_NOINC 0
#define DWAXIDMAC_TRANS_WIDTH_32 0
#define EINVAL 0
#define ENOMEM 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__chip__dw__hdata__m_data_width;
  int64_t chan__chip__dw__hdata__block_size;
  int64_t chan__id;
  int64_t chan__chip__dev;
  int64_t chan__direction;
  int64_t chan__config;
  int64_t hw_desc__lli;
  int64_t chan;
  int64_t hw_desc__llp;
  int64_t chan__chip__dw__hdata__restrict_axi_burst_len;
  int64_t chan__chip__dw__hdata__axi_rw_burst_len;
  int64_t hw_desc__lli__ctl_hi;
  int64_t hw_desc;
  int64_t hw_desc__lli__block_ts_lo;
  int64_t hw_desc__lli__ctl_lo;
  int64_t hw_desc__len;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
} St_dw_axi_dma_set_hw_desc;
St_dw_axi_dma_set_hw_desc dw_axi_dma_set_hw_desc(St_dw_axi_dma_set_hw_desc s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__chip__dw__hdata__m_data_width, int64_t in_chan__chip__dw__hdata__block_size, int64_t in_chan__id, int64_t in_chan__chip__dev, int64_t in_chan__direction, int64_t in_chan__config, int64_t in_hw_desc__lli, int64_t in_chan, int64_t in_hw_desc__llp, int64_t in_chan__chip__dw__hdata__restrict_axi_burst_len, int64_t in_chan__chip__dw__hdata__axi_rw_burst_len, int64_t in_hw_desc__lli__ctl_hi, int64_t in_hw_desc, int64_t in_hw_desc__lli__block_ts_lo, int64_t in_hw_desc__lli__ctl_lo, int64_t in_hw_desc__len, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t mem_addr, int64_t len) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_data_width_v0_0 = (1 << (in_chan__chip__dw__hdata__m_data_width)); int64_t lv_reg_width_v0_1 = 0; int64_t lv_mem_width_v0_2 = 0; int64_t lv_device_addr_v0_3 = 0; int64_t lv_axi_block_ts_v0_4 = 0; int64_t lv_block_ts_v0_5 = 0; int64_t lv_ctllo_v0_6 = 0; int64_t lv_ctlhi_v0_7 = 0; int64_t lv_burst_len_v0_8 = 0; int64_t lv_axi_block_ts_v1_9 = (in_chan__chip__dw__hdata__block_size[in_chan__id]); int64_t lv_mem_width_v1_10 = (in_ext_ret_0);  if (lv_mem_width_v1_10 > DWAXIDMAC_TRANS_WIDTH_32) {int64_t lv_mem_width_v2_11 = (DWAXIDMAC_TRANS_WIDTH_32);   } else { s.ret ^= (((in_ret)) ^ in_ret); } if (!in_ext_ret_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } else { if (((in_chan__direction) == (DMA_MEM_TO_DEV))) {int64_t lv_reg_width_v1_12 = (in_ext_ret_2); int64_t lv_device_addr_v1_13 = (in_chan__config.dst_addr); int64_t lv_ctllo_v1_14 = (lv_reg_width_v1_12 << CH_CTL_L_DST_WIDTH_POS |
			lv_mem_width_v2_11 << CH_CTL_L_SRC_WIDTH_POS |
			DWAXIDMAC_CH_CTL_L_NOINC << CH_CTL_L_DST_INC_POS |
			DWAXIDMAC_CH_CTL_L_INC << CH_CTL_L_SRC_INC_POS); int64_t lv_block_ts_v1_15 = (len >> lv_mem_width_v2_11);   if (lv_block_ts_v1_15 > lv_axi_block_ts_v1_9) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.hw_desc__lli ^= (((in_ext_ret_4)) ^ in_hw_desc__lli); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if ((!in_hw_desc__lli)) { s.ret ^= (((-ENOMEM)) ^ in_ret); } else {int64_t lv_ctlhi_v1_16 = (CH_CTL_H_LLI_VALID);  if (in_chan__chip__dw__hdata__restrict_axi_burst_len) {int64_t lv_burst_len_v1_17 = (in_chan__chip__dw__hdata__axi_rw_burst_len); int64_t lv_ctlhi_v2_18 = ((lv_ctlhi_v1_16) | (CH_CTL_H_ARLEN_EN | CH_CTL_H_AWLEN_EN |
			 lv_burst_len_v1_17 << CH_CTL_H_ARLEN_POS |
			 lv_burst_len_v1_17 << CH_CTL_H_AWLEN_POS));   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.hw_desc__lli__ctl_hi ^= ((((lv_ctlhi_v2_18))) ^ in_hw_desc__lli__ctl_hi); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_chan__direction == DMA_MEM_TO_DEV) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } s.hw_desc__lli__block_ts_lo ^= ((((lv_block_ts_v1_15 - 1))) ^ in_hw_desc__lli__block_ts_lo); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);int64_t lv_ctllo_v2_19 = ((lv_ctllo_v1_14) | (DWAXIDMAC_BURST_TRANS_LEN_4 << CH_CTL_L_DST_MSIZE_POS |
		 DWAXIDMAC_BURST_TRANS_LEN_4 << CH_CTL_L_SRC_MSIZE_POS));  s.hw_desc__lli__ctl_lo ^= ((((lv_ctllo_v2_19))) ^ in_hw_desc__lli__ctl_lo); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.hw_desc__len ^= (((len)) ^ in_hw_desc__len); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } } } else { if (((in_chan__direction) == (DMA_DEV_TO_MEM))) {int64_t lv_reg_width_v2_20 = (in_ext_ret_3); int64_t lv_device_addr_v2_21 = (in_chan__config.src_addr); int64_t lv_ctllo_v3_22 = (lv_reg_width_v2_20 << CH_CTL_L_SRC_WIDTH_POS |
			lv_mem_width_v2_11 << CH_CTL_L_DST_WIDTH_POS |
			DWAXIDMAC_CH_CTL_L_INC << CH_CTL_L_DST_INC_POS |
			DWAXIDMAC_CH_CTL_L_NOINC << CH_CTL_L_SRC_INC_POS); int64_t lv_block_ts_v2_23 = (len >> lv_reg_width_v2_20);   if (lv_block_ts_v2_23 > lv_axi_block_ts_v1_9) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.hw_desc__lli ^= (((in_ext_ret_4)) ^ in_hw_desc__lli); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if ((!in_hw_desc__lli)) { s.ret ^= (((-ENOMEM)) ^ in_ret); } else {int64_t lv_ctlhi_v3_24 = (CH_CTL_H_LLI_VALID);  if (in_chan__chip__dw__hdata__restrict_axi_burst_len) {int64_t lv_burst_len_v2_25 = (in_chan__chip__dw__hdata__axi_rw_burst_len); int64_t lv_ctlhi_v4_26 = ((lv_ctlhi_v3_24) | (CH_CTL_H_ARLEN_EN | CH_CTL_H_AWLEN_EN |
			 lv_burst_len_v2_25 << CH_CTL_H_ARLEN_POS |
			 lv_burst_len_v2_25 << CH_CTL_H_AWLEN_POS));   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.hw_desc__lli__ctl_hi ^= ((((lv_ctlhi_v4_26))) ^ in_hw_desc__lli__ctl_hi); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_chan__direction == DMA_MEM_TO_DEV) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } s.hw_desc__lli__block_ts_lo ^= ((((lv_block_ts_v2_23 - 1))) ^ in_hw_desc__lli__block_ts_lo); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);int64_t lv_ctllo_v4_27 = ((lv_ctllo_v3_22) | (DWAXIDMAC_BURST_TRANS_LEN_4 << CH_CTL_L_DST_MSIZE_POS |
		 DWAXIDMAC_BURST_TRANS_LEN_4 << CH_CTL_L_SRC_MSIZE_POS));  s.hw_desc__lli__ctl_lo ^= ((((lv_ctllo_v4_27))) ^ in_hw_desc__lli__ctl_lo); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.hw_desc__len ^= (((len)) ^ in_hw_desc__len); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } } } else { s.ret ^= (((-EINVAL)) ^ in_ret); } } }
  return s;
}
