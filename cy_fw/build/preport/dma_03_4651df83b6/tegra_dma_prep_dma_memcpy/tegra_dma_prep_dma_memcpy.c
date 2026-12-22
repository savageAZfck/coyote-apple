#include <stdint.h>
#define DMA_PREP_INTERRUPT 0
#define TEGRA_GPCDMA_CSR_DMA_MEM2MEM 0
#define TEGRA_GPCDMA_CSR_IE_EOC 0
#define TEGRA_GPCDMA_CSR_IRQ_MASK 0
#define TEGRA_GPCDMA_CSR_ONCE 0
#define TEGRA_GPCDMA_CSR_WEIGHT 0
#define TEGRA_GPCDMA_MCSEQ_BURST_16 0
#define TEGRA_GPCDMA_MCSEQ_REQ_COUNT 0
#define TEGRA_GPCDMA_MCSEQ_STREAM_ID0_MASK 0
#define TEGRA_GPCDMA_MCSEQ_STREAM_ID1_MASK 0
#define TEGRA_GPCDMA_MCSEQ_WRAP0 0
#define TEGRA_GPCDMA_MCSEQ_WRAP1 0
#define TEGRA_GPCDMA_MCSEQ_WRAP_NONE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dc__tdma__chip_data__max_dma_count;
  int64_t dc;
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
} St_tegra_dma_prep_dma_memcpy;
St_tegra_dma_prep_dma_memcpy tegra_dma_prep_dma_memcpy(St_tegra_dma_prep_dma_memcpy s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dc__tdma__chip_data__max_dma_count, int64_t in_dc, int64_t in_dc__regs__mc_seq, int64_t in_dma_desc__bytes_req, int64_t in_dma_desc__sg_count, int64_t in_dma_desc__sg_req, int64_t in_dma_desc__cyclic, int64_t in_dc__vc, int64_t in_dma_desc__vd, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t dest, int64_t src, int64_t len, int64_t flags) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ;int64_t lv_max_dma_count_v0_0 = 0; int64_t lv_csr_v0_1 = 0; int64_t lv_mc_seq_v0_2 = 0; int64_t lv_max_dma_count_v1_3 = (in_dc__tdma__chip_data__max_dma_count);  if ((len & 3) || (src & 3) || (dest & 3) || len > lv_max_dma_count_v1_3) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_csr_v1_4 = (TEGRA_GPCDMA_CSR_DMA_MEM2MEM); int64_t lv_csr_v2_5 = ((lv_csr_v1_4) | (TEGRA_GPCDMA_CSR_ONCE)); int64_t lv_csr_v3_6 = ((lv_csr_v2_5) | (TEGRA_GPCDMA_CSR_IRQ_MASK));  if (flags & DMA_PREP_INTERRUPT) {int64_t lv_csr_v4_7 = ((lv_csr_v3_6) | (TEGRA_GPCDMA_CSR_IE_EOC));   } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_csr_v5_8 = ((lv_csr_v4_7) | (((1) & (TEGRA_GPCDMA_CSR_WEIGHT) ))); int64_t lv_mc_seq_v1_9 = (in_ext_ret_0); int64_t lv_mc_seq_v2_10 = ((lv_mc_seq_v1_9) & ((TEGRA_GPCDMA_MCSEQ_STREAM_ID0_MASK) |
		  (TEGRA_GPCDMA_MCSEQ_STREAM_ID1_MASK))); int64_t lv_mc_seq_v3_11 = ((lv_mc_seq_v2_10) | (((TEGRA_GPCDMA_MCSEQ_WRAP_NONE) & (TEGRA_GPCDMA_MCSEQ_WRAP0) ))); int64_t lv_mc_seq_v4_12 = ((lv_mc_seq_v3_11) | (((TEGRA_GPCDMA_MCSEQ_WRAP_NONE) & (TEGRA_GPCDMA_MCSEQ_WRAP1) ))); int64_t lv_mc_seq_v5_13 = ((lv_mc_seq_v4_12) | (((1) & (TEGRA_GPCDMA_MCSEQ_REQ_COUNT) ))); int64_t lv_mc_seq_v6_14 = ((lv_mc_seq_v5_13) | (TEGRA_GPCDMA_MCSEQ_BURST_16));  dma_desc = in_ext_ret_1; if (!dma_desc) { s.ret ^= (((0)) ^ in_ret); } else { s.dma_desc__bytes_req ^= (((len)) ^ in_dma_desc__bytes_req); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.dma_desc__sg_count ^= (((1)) ^ in_dma_desc__sg_count); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); sg_req = in_dma_desc__sg_req; sg_req[0].src = src; sg_req[0].dst = dest; sg_req[0].wcount = ((len - 4) >> 2); sg_req[0].lv_csr_v5_8 = lv_csr_v5_8; sg_req[0].mmio_seq = 0; sg_req[0].lv_mc_seq_v6_14 = lv_mc_seq_v6_14; sg_req[0].len = len; s.dma_desc__cyclic ^= (((0)) ^ in_dma_desc__cyclic); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((in_ext_ret_2)) ^ in_ret); } }
  return s;
}
