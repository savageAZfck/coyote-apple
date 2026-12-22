#include <stdint.h>
#define ENOMEM 0
#define NVME_CMBSZ_SQS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__cmb_use_sqes;
  int64_t dev__cmbsz;
  int64_t nvmeq__sq_cmds;
  int64_t dev;
  int64_t nvmeq;
  int64_t nvmeq__sq_dma_addr;
  int64_t nvmeq__flags;
  int64_t dev__dev;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t dma_live_0;
} St_nvme_alloc_sq_cmds;
St_nvme_alloc_sq_cmds nvme_alloc_sq_cmds(St_nvme_alloc_sq_cmds s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__cmb_use_sqes, int64_t in_dev__cmbsz, int64_t in_nvmeq__sq_cmds, int64_t in_dev, int64_t in_nvmeq, int64_t in_nvmeq__sq_dma_addr, int64_t in_nvmeq__flags, int64_t in_dev__dev, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_dma_live_0, int64_t qid) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (qid && in_dev__cmb_use_sqes && (in_dev__cmbsz & NVME_CMBSZ_SQS)) { s.nvmeq__sq_cmds ^= (((in_ext_ret_1)) ^ in_nvmeq__sq_cmds); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_nvmeq__sq_cmds) { s.nvmeq__sq_dma_addr ^= (((in_ext_ret_2)) ^ in_nvmeq__sq_dma_addr); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_nvmeq__sq_dma_addr) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.nvmeq__sq_cmds ^= (((in_dma_live_0 = 1)) ^ in_nvmeq__sq_cmds); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!in_nvmeq__sq_cmds) { s.ret ^= (((-ENOMEM)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } else { s.nvmeq__sq_cmds ^= (((in_dma_live_0 = 1)) ^ in_nvmeq__sq_cmds); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!in_nvmeq__sq_cmds) { s.ret ^= (((-ENOMEM)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } else { s.nvmeq__sq_cmds ^= (((in_dma_live_0 = 1)) ^ in_nvmeq__sq_cmds); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!in_nvmeq__sq_cmds) { s.ret ^= (((-ENOMEM)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
