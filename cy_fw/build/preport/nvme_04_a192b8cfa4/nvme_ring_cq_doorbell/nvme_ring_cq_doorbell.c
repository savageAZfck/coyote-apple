#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t nvmeq__cq_head;
  int64_t nvmeq__dbbuf_cq_db;
  int64_t nvmeq__dbbuf_cq_ei;
  int64_t nvmeq__q_db;
  int64_t nvmeq__dev__db_stride;
  int64_t ext_ret_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
} St_nvme_ring_cq_doorbell;
St_nvme_ring_cq_doorbell nvme_ring_cq_doorbell(St_nvme_ring_cq_doorbell s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_nvmeq__cq_head, int64_t in_nvmeq__dbbuf_cq_db, int64_t in_nvmeq__dbbuf_cq_ei, int64_t in_nvmeq__q_db, int64_t in_nvmeq__dev__db_stride, int64_t in_ext_ret_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_head_v0_0 = in_nvmeq__cq_head;  if (in_ext_ret_0) { s.mmio_out_0 ^= (((lv_head_v0_0)) ^ in_mmio_out_0);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); 
  return s;
}
