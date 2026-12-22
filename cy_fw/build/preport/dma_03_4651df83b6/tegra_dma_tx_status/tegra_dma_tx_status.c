#include <stdint.h>
#define DMA_COMPLETE 0
#define DMA_PAUSED 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dc;
  int64_t txstate;
  int64_t dc__status;
  int64_t dc__vc;
  int64_t dma_desc__bytes_req;
  int64_t dc__dma_desc;
  int64_t dc__dma_desc__vd;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_tegra_dma_tx_status;
St_tegra_dma_tx_status tegra_dma_tx_status(St_tegra_dma_tx_status s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dc, int64_t in_txstate, int64_t in_dc__status, int64_t in_dc__vc, int64_t in_dma_desc__bytes_req, int64_t in_dc__dma_desc, int64_t in_dc__dma_desc__vd, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t cookie) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ;int64_t lv_residual_v0_0 = 0; int64_t lv_flags_v0_1 = 0;  enum dma_status ret; ret = in_ext_ret_0; if (ret == DMA_COMPLETE) { s.ret ^= (((ret)) ^ in_ret); } else { if (in_dc__status == DMA_PAUSED) { ret = DMA_PAUSED;  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); vd = in_ext_ret_1; if (vd) { dma_desc = in_ext_ret_2;int64_t lv_residual_v1_2 = (in_dma_desc__bytes_req);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (in_dc__dma_desc && in_dc__dma_desc__vd.tx.cookie == cookie) {int64_t lv_residual_v2_3 = (in_ext_ret_3);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); }
  return s;
}
