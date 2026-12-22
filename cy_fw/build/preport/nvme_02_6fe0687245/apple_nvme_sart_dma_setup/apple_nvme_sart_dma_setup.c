#include <stdint.h>
#define EINVAL 0
#define ENOMEM 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t bfr__iova;
  int64_t bfr__size;
  int64_t bfr__buffer;
  int64_t cookie__dev;
  int64_t cookie__sart;
  int64_t dma_live_0;
  int64_t ext_ret_0;
} St_apple_nvme_sart_dma_setup;
St_apple_nvme_sart_dma_setup apple_nvme_sart_dma_setup(St_apple_nvme_sart_dma_setup s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_bfr__iova, int64_t in_bfr__size, int64_t in_bfr__buffer, int64_t in_cookie__dev, int64_t in_cookie__sart, int64_t in_dma_live_0, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; int64_t ret; if (in_bfr__iova) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { if (!in_bfr__size) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.bfr__buffer ^= (((in_dma_live_0 = 1)) ^ in_bfr__buffer); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!in_bfr__buffer) { s.ret ^= (((-ENOMEM)) ^ in_ret); } else { ret = in_ext_ret_0; if (ret) { s.dma_live_0 ^= (((0)) ^ in_dma_live_0); s.bfr__buffer ^= (((0)) ^ in_bfr__buffer); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((-ENOMEM)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } }
  return s;
}
