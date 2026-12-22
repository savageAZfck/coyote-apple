#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t q__lock;
  int64_t q__is_adminq;
  int64_t q__sqes;
  int64_t q__sq_tail;
  int64_t cmd;
  int64_t q__hw__max_queue_depth;
  int64_t q__sq_db;
  int64_t ext_ret_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
} St_apple_nvme_submit_cmd_t8015;
St_apple_nvme_submit_cmd_t8015 apple_nvme_submit_cmd_t8015(St_apple_nvme_submit_cmd_t8015 s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_q__lock, int64_t in_q__is_adminq, int64_t in_q__sqes, int64_t in_q__sq_tail, int64_t in_cmd, int64_t in_q__hw__max_queue_depth, int64_t in_q__sq_db, int64_t in_ext_ret_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_q__is_adminq) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { in_ext_ret_0;  } if (++in_q__sq_tail == in_q__hw__max_queue_depth) { s.q__sq_tail ^= (((0)) ^ in_q__sq_tail);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.mmio_out_0 ^= (((in_q__sq_tail)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
