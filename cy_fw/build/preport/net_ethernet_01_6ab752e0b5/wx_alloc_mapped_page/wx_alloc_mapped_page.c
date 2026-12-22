#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t bi;
  int64_t rx_ring__page_pool;
  int64_t bi__dma;
  int64_t bi__page;
  int64_t bi__page_offset;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_wx_alloc_mapped_page;
St_wx_alloc_mapped_page wx_alloc_mapped_page(St_wx_alloc_mapped_page s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_bi, int64_t in_rx_ring__page_pool, int64_t in_bi__dma, int64_t in_bi__page, int64_t in_bi__page_offset, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_dma_v0_0 = 0;  if ((in_bi)) { s.ret ^= (((1)) ^ in_ret); } else { s.bi ^= (((in_ext_ret_0)) ^ in_bi); if ((!in_bi)) { s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_dma_v1_1 = (in_ext_ret_1);  s.bi__dma ^= (((lv_dma_v1_1)) ^ in_bi__dma); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.bi__page ^= (((in_bi)) ^ in_bi__page); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.bi__page_offset ^= (((0)) ^ in_bi__page_offset); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((1)) ^ in_ret); } }
  return s;
}
