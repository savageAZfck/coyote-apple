#include <stdint.h>
#define ENOMEM 0
#define NVME_CTRL_PAGE_SIZE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__q_depth;
  int64_t dev__cmb_size;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_cmb_qdepth;
St_nvme_cmb_qdepth nvme_cmb_qdepth(St_nvme_cmb_qdepth s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__q_depth, int64_t in_dev__cmb_size, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t nr_io_queues, int64_t entry_size) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_q_depth_v0_0 = in_dev__q_depth; int64_t lv_q_size_aligned_v0_1 = (NVME_CTRL_PAGE_SIZE);  if (lv_q_size_aligned_v0_1 * nr_io_queues > in_dev__cmb_size) {int64_t lv_mem_per_q_v0_2 = in_ext_ret_0; int64_t lv_mem_per_q_v1_3 = ((NVME_CTRL_PAGE_SIZE)); int64_t lv_q_depth_v1_4 = (in_ext_ret_1);  if (lv_q_depth_v1_4 < 64) { s.ret ^= (((-ENOMEM)) ^ in_ret); } else { s.ret ^= (((lv_q_depth_v1_4)) ^ in_ret); } } else { s.ret ^= (((lv_q_depth_v1_4)) ^ in_ret); }
  return s;
}
