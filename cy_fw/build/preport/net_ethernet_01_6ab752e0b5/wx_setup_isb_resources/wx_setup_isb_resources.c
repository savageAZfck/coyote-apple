#include <stdint.h>
#define ENOMEM 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t wx__isb_mem;
  int64_t wx__dev;
  int64_t wx__isb_dma;
  int64_t wx;
  int64_t dma_live_0;
} St_wx_setup_isb_resources;
St_wx_setup_isb_resources wx_setup_isb_resources(St_wx_setup_isb_resources s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_wx__isb_mem, int64_t in_wx__dev, int64_t in_wx__isb_dma, int64_t in_wx, int64_t in_dma_live_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (in_wx__isb_mem) { s.ret ^= (((0)) ^ in_ret); } else { s.wx__isb_mem ^= (((in_dma_live_0 = 1)) ^ in_wx__isb_mem); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!in_wx__isb_mem) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-ENOMEM)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
