#include <stdint.h>
#define DMA_DEV_TO_MEM 0
#define DMA_MEM_TO_DEV 0
#define DWAXIDMAC_TRANS_WIDTH_32 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__chip__dw__hdata__block_size;
  int64_t chan__id;
  int64_t chan__chip__dw__hdata__m_data_width;
  int64_t chan__config;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_calculate_block_len;
St_calculate_block_len calculate_block_len(St_calculate_block_len s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__chip__dw__hdata__block_size, int64_t in_chan__id, int64_t in_chan__chip__dw__hdata__m_data_width, int64_t in_chan__config, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t dma_addr, int64_t buf_len, int64_t direction) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_data_width_v0_0 = 0; int64_t lv_reg_width_v0_1 = 0; int64_t lv_mem_width_v0_2 = 0; int64_t lv_axi_block_ts_v0_3 = 0; int64_t lv_block_len_v0_4 = 0; int64_t lv_axi_block_ts_v1_5 = (in_chan__chip__dw__hdata__block_size[in_chan__id]);  if (((direction) == (DMA_MEM_TO_DEV))) {int64_t lv_data_width_v1_6 = ((1 << (in_chan__chip__dw__hdata__m_data_width))); int64_t lv_mem_width_v1_7 = (in_ext_ret_0);  if (lv_mem_width_v1_7 > DWAXIDMAC_TRANS_WIDTH_32) {int64_t lv_mem_width_v2_8 = (DWAXIDMAC_TRANS_WIDTH_32);   } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_block_len_v1_9 = (lv_axi_block_ts_v1_5 << lv_mem_width_v2_8);   } else { if (((direction) == (DMA_DEV_TO_MEM))) {int64_t lv_reg_width_v1_10 = (in_ext_ret_1); int64_t lv_block_len_v2_11 = (lv_axi_block_ts_v1_5 << lv_reg_width_v1_10);   } else {int64_t lv_block_len_v3_12 = (0);   } } s.ret ^= (((lv_block_len_v3_12)) ^ in_ret);
  return s;
}
