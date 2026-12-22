#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t nvmeq__sq_tail;
  int64_t nvmeq__q_depth;
  int64_t nvmeq__last_sq_tail;
  int64_t nvmeq__dbbuf_sq_db;
  int64_t nvmeq__dbbuf_sq_ei;
  int64_t nvmeq__q_db;
  int64_t ext_ret_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
} St_nvme_write_sq_db;
St_nvme_write_sq_db nvme_write_sq_db(St_nvme_write_sq_db s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_nvmeq__sq_tail, int64_t in_nvmeq__q_depth, int64_t in_nvmeq__last_sq_tail, int64_t in_nvmeq__dbbuf_sq_db, int64_t in_nvmeq__dbbuf_sq_ei, int64_t in_nvmeq__q_db, int64_t in_ext_ret_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t write_sq) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (!write_sq) {int64_t lv_next_tail_v0_0 = in_nvmeq__sq_tail + 1;  if (lv_next_tail_v0_0 == in_nvmeq__q_depth) {int64_t lv_next_tail_v1_1 = (0);   } else { s.ret ^= (((in_ret)) ^ in_ret); } if (lv_next_tail_v1_1 != in_nvmeq__last_sq_tail) { s.ret ^= (((0)) ^ in_ret); } else { if (in_ext_ret_0) { s.mmio_out_0 ^= (((in_nvmeq__sq_tail)) ^ in_mmio_out_0);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.nvmeq__last_sq_tail ^= (((in_nvmeq__sq_tail)) ^ in_nvmeq__last_sq_tail); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } } else { if (in_ext_ret_0) { s.mmio_out_0 ^= (((in_nvmeq__sq_tail)) ^ in_mmio_out_0);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.nvmeq__last_sq_tail ^= (((in_nvmeq__sq_tail)) ^ in_nvmeq__last_sq_tail); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  }
  return s;
}
