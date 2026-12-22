#include <stdint.h>
#define APPLE_NVME_IOSQES 0
#define ENOMEM 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t q;
  int64_t q__cqes;
  int64_t anv__dev;
  int64_t q__cq_dma_addr;
  int64_t anv__hw__has_lsq_nvmmu;
  int64_t q__sqes;
  int64_t q__sq_dma_addr;
  int64_t q__tcbs;
  int64_t anv__hw__max_queue_depth;
  int64_t q__tcb_dma_addr;
  int64_t q__cq_phase;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_apple_nvme_queue_alloc;
St_apple_nvme_queue_alloc apple_nvme_queue_alloc(St_apple_nvme_queue_alloc s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_q, int64_t in_q__cqes, int64_t in_anv__dev, int64_t in_q__cq_dma_addr, int64_t in_anv__hw__has_lsq_nvmmu, int64_t in_q__sqes, int64_t in_q__sq_dma_addr, int64_t in_q__tcbs, int64_t in_anv__hw__max_queue_depth, int64_t in_q__tcb_dma_addr, int64_t in_q__cq_phase, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_depth_v0_0 = in_ext_ret_0; int64_t lv_iosq_size_v0_1 = 0;  s.q__cqes ^= (((in_ext_ret_1)) ^ in_q__cqes); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!in_q__cqes) { s.ret ^= (((-ENOMEM)) ^ in_ret); } else { if (in_anv__hw__has_lsq_nvmmu) {int64_t lv_iosq_size_v1_2 = (lv_depth_v0_0 * sizeof(struct nvme_command));   } else {int64_t lv_iosq_size_v2_3 = (lv_depth_v0_0 << APPLE_NVME_IOSQES);   } s.q__sqes ^= (((in_ext_ret_2)) ^ in_q__sqes); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!in_q__sqes) { s.ret ^= (((-ENOMEM)) ^ in_ret); } else { if (in_anv__hw__has_lsq_nvmmu) { s.q__tcbs ^= (((in_ext_ret_3)) ^ in_q__tcbs); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!in_q__tcbs) { s.ret ^= (((-ENOMEM)) ^ in_ret); } else { s.q__cq_phase ^= (((1)) ^ in_q__cq_phase); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } } else { s.q__cq_phase ^= (((1)) ^ in_q__cq_phase); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } } }
  return s;
}
