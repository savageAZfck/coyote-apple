#include <stdint.h>
#define BLK_STS_OK 0
#define BLK_STS_RESOURCE 0
#define NVME_CTRL_PAGE_SIZE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t bv__bv_offset;
  int64_t req__first_dma;
  int64_t anv__dev;
  int64_t bv;
  int64_t req;
  int64_t req__dma_len;
  int64_t bv__bv_len;
  int64_t cmnd__dptr;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_apple_nvme_setup_prp_simple;
St_apple_nvme_setup_prp_simple apple_nvme_setup_prp_simple(St_apple_nvme_setup_prp_simple s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_bv__bv_offset, int64_t in_req__first_dma, int64_t in_anv__dev, int64_t in_bv, int64_t in_req, int64_t in_req__dma_len, int64_t in_bv__bv_len, int64_t in_cmnd__dptr, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_offset_v0_0 = in_bv__bv_offset & (NVME_CTRL_PAGE_SIZE - 1); int64_t lv_first_prp_len_v0_1 = NVME_CTRL_PAGE_SIZE - lv_offset_v0_0;  s.req__first_dma ^= (((in_ext_ret_1)) ^ in_req__first_dma); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_ext_ret_2) { s.ret ^= (((BLK_STS_RESOURCE)) ^ in_ret); } else { s.req__dma_len ^= (((in_bv__bv_len)) ^ in_req__dma_len); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); in_cmnd__dptr.prp1 = (in_req__first_dma); if (in_bv__bv_len > lv_first_prp_len_v0_1) { in_cmnd__dptr.prp2 = (in_req__first_dma + lv_first_prp_len_v0_1);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((BLK_STS_OK)) ^ in_ret); }
  return s;
}
