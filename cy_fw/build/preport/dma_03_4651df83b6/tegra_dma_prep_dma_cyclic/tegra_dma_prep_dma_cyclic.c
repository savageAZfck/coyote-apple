#include <stdint.h>
#define DMA_DEV_TO_MEM 0
#define DMA_MEM_TO_DEV 0
#define DMA_PREP_INTERRUPT 0
#define DMA_SLAVE_BUSWIDTH_UNDEFINED 0
#define TEGRA_GPCDMA_CSR_IE_EOC 0
#define TEGRA_GPCDMA_CSR_IRQ_MASK 0
#define TEGRA_GPCDMA_CSR_ONCE 0
#define TEGRA_GPCDMA_CSR_REQ_SEL_MASK 0
#define TEGRA_GPCDMA_CSR_WEIGHT 0
#define TEGRA_GPCDMA_MCSEQ_BURST_16 0
#define TEGRA_GPCDMA_MCSEQ_BURST_2 0
#define TEGRA_GPCDMA_MCSEQ_REQ_COUNT 0
#define TEGRA_GPCDMA_MCSEQ_STREAM_ID0_MASK 0
#define TEGRA_GPCDMA_MCSEQ_WRAP0 0
#define TEGRA_GPCDMA_MCSEQ_WRAP1 0
#define TEGRA_GPCDMA_MCSEQ_WRAP_NONE 0
#define TEGRA_GPCDMA_MMIOSEQ_WRAP_WORD 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dc;
  int64_t dc__config_init;
  int64_t dc__tdma__chip_data__max_dma_count;
  int64_t dc__slave_id;
  int64_t dc__regs__mc_seq;
  int64_t dma_desc__bytes_req;
  int64_t dma_desc__sg_count;
  int64_t dma_desc__sg_req;
  int64_t dma_desc__cyclic;
  int64_t dc__vc;
  int64_t dma_desc__vd;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
} St_tegra_dma_prep_dma_cyclic;
St_tegra_dma_prep_dma_cyclic tegra_dma_prep_dma_cyclic(St_tegra_dma_prep_dma_cyclic s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dc, int64_t in_dc__config_init, int64_t in_dc__tdma__chip_data__max_dma_count, int64_t in_dc__slave_id, int64_t in_dc__regs__mc_seq, int64_t in_dma_desc__bytes_req, int64_t in_dma_desc__sg_count, int64_t in_dma_desc__sg_req, int64_t in_dma_desc__cyclic, int64_t in_dc__vc, int64_t in_dma_desc__vd, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5, int64_t buf_addr, int64_t buf_len, int64_t period_len, int64_t direction, int64_t flags) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

enum dma_slave_buswidth slave_bw = DMA_SLAVE_BUSWIDTH_UNDEFINED;int64_t lv_csr_v0_0 = 0; int64_t lv_mc_seq_v0_1 = 0; int64_t lv_mmio_seq_v0_2 = 0; int64_t lv_burst_size_v0_3 = 0; int64_t lv_apb_ptr_v0_4 = 0; int64_t lv_max_dma_count_v0_5 = 0; int64_t lv_len_v0_6 = 0; int64_t lv_period_count_v0_7 = 0; int64_t lv_i_v0_8 = 0;  ; ; ;int64_t lv_mem_v0_9 = buf_addr;  int64_t ret; if (!buf_len || !period_len) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { if (!in_dc__config_init) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { ret = in_ext_ret_0; if (ret) { s.ret ^= (((0)) ^ in_ret); } else { if (buf_len % period_len) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_len_v1_10 = (period_len); int64_t lv_max_dma_count_v1_11 = (in_dc__tdma__chip_data__max_dma_count);  if ((lv_len_v1_10 & 3) || (buf_addr & 3) || lv_len_v1_10 > lv_max_dma_count_v1_11) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { ret = in_ext_ret_1; if (ret < 0) { s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_csr_v1_12 = ((lv_csr_v0_0) & (~TEGRA_GPCDMA_CSR_ONCE)); int64_t lv_csr_v2_13 = ((lv_csr_v1_12) | (((in_dc__slave_id) & (TEGRA_GPCDMA_CSR_REQ_SEL_MASK) ))); int64_t lv_csr_v3_14 = ((lv_csr_v2_13) | (TEGRA_GPCDMA_CSR_IRQ_MASK)); int64_t lv_csr_v4_15 = ((lv_csr_v3_14) | (((1) & (TEGRA_GPCDMA_CSR_WEIGHT) )));  if (flags & DMA_PREP_INTERRUPT) {int64_t lv_csr_v5_16 = ((lv_csr_v4_15) | (TEGRA_GPCDMA_CSR_IE_EOC));   } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_mmio_seq_v1_17 = ((lv_mmio_seq_v0_2) | (((1) & (TEGRA_GPCDMA_MMIOSEQ_WRAP_WORD) ))); int64_t lv_mc_seq_v1_18 = (in_ext_ret_2); int64_t lv_mc_seq_v2_19 = ((lv_mc_seq_v1_18) & (TEGRA_GPCDMA_MCSEQ_STREAM_ID0_MASK)); int64_t lv_mc_seq_v3_20 = ((lv_mc_seq_v2_19) | (((TEGRA_GPCDMA_MCSEQ_WRAP_NONE) & (TEGRA_GPCDMA_MCSEQ_WRAP0) ))); int64_t lv_mc_seq_v4_21 = ((lv_mc_seq_v3_20) | (((TEGRA_GPCDMA_MCSEQ_WRAP_NONE) & (TEGRA_GPCDMA_MCSEQ_WRAP1) ))); int64_t lv_mc_seq_v5_22 = ((lv_mc_seq_v4_21) | (((1) & (TEGRA_GPCDMA_MCSEQ_REQ_COUNT) )));  if (lv_burst_size_v0_3 == 64) {int64_t lv_mc_seq_v6_23 = ((lv_mc_seq_v5_22) | (TEGRA_GPCDMA_MCSEQ_BURST_16));   } else {int64_t lv_mc_seq_v7_24 = ((lv_mc_seq_v6_23) | (TEGRA_GPCDMA_MCSEQ_BURST_2));   }int64_t lv_period_count_v1_25 = (buf_len / period_len);  dma_desc = in_ext_ret_3; if (!dma_desc) { s.ret ^= (((0)) ^ in_ret); } else { s.dma_desc__bytes_req ^= (((buf_len)) ^ in_dma_desc__bytes_req); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.dma_desc__sg_count ^= (((lv_period_count_v1_25)) ^ in_dma_desc__sg_count); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); sg_req = in_dma_desc__sg_req; for(lv_i_v0_8 = 0; lv_i_v0_8 < lv_period_count_v1_25; lv_i_v0_8++) {int64_t lv_mmio_seq_v2_26 = ((lv_mmio_seq_v1_17) | (in_ext_ret_4)); 
		if(direction == DMA_MEM_TO_DEV) {
			sg_req[lv_i_v0_8].src = lv_mem_v0_9;
			sg_req[lv_i_v0_8].dst = lv_apb_ptr_v0_4;
		} else if(direction == DMA_DEV_TO_MEM) {
			sg_req[lv_i_v0_8].src = lv_apb_ptr_v0_4;
			sg_req[lv_i_v0_8].dst = lv_mem_v0_9;
		}
		/*
		 * Word count register takes input in words. Writing a value
		 * of N into word count register means a req of (N+1) words.
		 */
		sg_req[lv_i_v0_8].wcount = ((lv_len_v1_10 - 4) >> 2);
		sg_req[lv_i_v0_8].lv_csr_v5_16 = lv_csr_v5_16;
		sg_req[lv_i_v0_8].lv_mmio_seq_v2_26 = lv_mmio_seq_v2_26;
		sg_req[lv_i_v0_8].lv_mc_seq_v7_24 = lv_mc_seq_v7_24;
		sg_req[lv_i_v0_8].lv_len_v1_10 = lv_len_v1_10;int64_t lv_mem_v1_27 = ((lv_mem_v0_9) + (lv_len_v1_10)); 
	} s.dma_desc__cyclic ^= (((1)) ^ in_dma_desc__cyclic); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((in_ext_ret_5)) ^ in_ret); } } } } } } }
  return s;
}
