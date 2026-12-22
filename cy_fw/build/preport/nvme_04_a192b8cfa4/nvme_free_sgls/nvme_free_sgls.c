#include <stdint.h>
#define NVME_SGL_FMT_DATA_DESC 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t req;
  int64_t sge__length;
  int64_t sge__type;
  int64_t sge__addr;
  int64_t sg_list;
  int64_t ext_ret_0;
} St_nvme_free_sgls;
St_nvme_free_sgls nvme_free_sgls(St_nvme_free_sgls s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_req, int64_t in_sge__length, int64_t in_sge__type, int64_t in_sge__addr, int64_t in_sg_list, int64_t in_ext_ret_0, int64_t attrs) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; enum dma_data_direction dir = in_ext_ret_0;int64_t lv_len_v0_0 = (in_sge__length);  ;int64_t lv_i_v0_1 = 0;  if (in_sge__type == (NVME_SGL_FMT_DATA_DESC << 4)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { for(lv_i_v0_1 = 0; lv_i_v0_1 < lv_len_v0_0 / sizeof(*in_sg_list); lv_i_v0_1++)
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); }
  return s;
}
