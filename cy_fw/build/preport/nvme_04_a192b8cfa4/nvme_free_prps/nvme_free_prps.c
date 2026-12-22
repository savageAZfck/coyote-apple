#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t req__nr_dma_vecs;
  int64_t req__dev__dev;
  int64_t req__dma_vecs;
  int64_t req;
  int64_t req__dev__dmavec_mempool;
  int64_t ext_ret_0;
} St_nvme_free_prps;
St_nvme_free_prps nvme_free_prps(St_nvme_free_prps s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_req__nr_dma_vecs, int64_t in_req__dev__dev, int64_t in_req__dma_vecs, int64_t in_req, int64_t in_req__dev__dmavec_mempool, int64_t in_ext_ret_0, int64_t attrs) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_i_v0_0 = 0;  for(lv_i_v0_0 = 0; lv_i_v0_0 < in_req__nr_dma_vecs; lv_i_v0_0++)
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
