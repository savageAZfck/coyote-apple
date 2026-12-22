#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tx_ring__flags;
  int64_t tx_ring__q_vector;
  int64_t tx_ring__headwb_mem;
  int64_t tx_ring__dev;
  int64_t tx_ring__headwb_dma;
  int64_t ext_ret_0;
  int64_t dma_live_0;
} St_wx_setup_headwb_resources;
St_wx_setup_headwb_resources wx_setup_headwb_resources(St_wx_setup_headwb_resources s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tx_ring__flags, int64_t in_tx_ring__q_vector, int64_t in_tx_ring__headwb_mem, int64_t in_tx_ring__dev, int64_t in_tx_ring__headwb_dma, int64_t in_ext_ret_0, int64_t in_dma_live_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (!in_ext_ret_0) { s.ret ^= (((0)) ^ in_ret); } else { if (!in_tx_ring__q_vector) { s.ret ^= (((0)) ^ in_ret); } else { s.tx_ring__headwb_mem ^= (((in_dma_live_0 = 1)) ^ in_tx_ring__headwb_mem); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!in_tx_ring__headwb_mem) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } }
  return s;
}
