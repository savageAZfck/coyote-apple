#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t nvmeq__sq_cmds;
  int64_t nvmeq__sq_tail;
  int64_t nvmeq__sqes;
  int64_t cmd;
  int64_t nvmeq__q_depth;
  int64_t ext_ret_0;
} St_nvme_sq_copy_cmd;
St_nvme_sq_copy_cmd nvme_sq_copy_cmd(St_nvme_sq_copy_cmd s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_nvmeq__sq_cmds, int64_t in_nvmeq__sq_tail, int64_t in_nvmeq__sqes, int64_t in_cmd, int64_t in_nvmeq__q_depth, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (++in_nvmeq__sq_tail == in_nvmeq__q_depth) { s.nvmeq__sq_tail ^= (((0)) ^ in_nvmeq__sq_tail);  } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
