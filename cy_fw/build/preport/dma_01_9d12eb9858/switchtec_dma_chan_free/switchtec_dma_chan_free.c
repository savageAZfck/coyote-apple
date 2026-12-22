#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t swdma_chan__submit_lock;
  int64_t swdma_chan__ring_active;
  int64_t swdma_chan__complete_lock;
  int64_t swdma_chan__comp_ring_active;
  int64_t pdev;
  int64_t swdma_chan__irq;
  int64_t swdma_chan;
  int64_t swdma_chan__desc_task;
} St_switchtec_dma_chan_free;
St_switchtec_dma_chan_free switchtec_dma_chan_free(St_switchtec_dma_chan_free s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_swdma_chan__submit_lock, int64_t in_swdma_chan__ring_active, int64_t in_swdma_chan__complete_lock, int64_t in_swdma_chan__comp_ring_active, int64_t in_pdev, int64_t in_swdma_chan__irq, int64_t in_swdma_chan, int64_t in_swdma_chan__desc_task) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.swdma_chan__ring_active ^= (((0)) ^ in_swdma_chan__ring_active); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.swdma_chan__comp_ring_active ^= (((0)) ^ in_swdma_chan__comp_ring_active); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);
  return s;
}
