#include <stdint.h>
#define NVME_DEFAULT_KATO 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl;
  int64_t ctrl__flags;
  int64_t ctrl__kato;
  int64_t ctrl__queue_count;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_start_ctrl;
St_nvme_start_ctrl nvme_start_ctrl(St_nvme_start_ctrl s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl, int64_t in_ctrl__flags, int64_t in_ctrl__kato, int64_t in_ctrl__queue_count, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_ext_ret_0 &&
	    in_ext_ret_1) { if (!in_ctrl__kato) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ctrl__kato ^= (((NVME_DEFAULT_KATO)) ^ in_ctrl__kato); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_ctrl__queue_count > 1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
