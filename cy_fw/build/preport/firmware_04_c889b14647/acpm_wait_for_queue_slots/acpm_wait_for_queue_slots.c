#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t achan__rx;
  int64_t achan__acpm__dev;
  int64_t achan__tx;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_acpm_wait_for_queue_slots;
St_acpm_wait_for_queue_slots acpm_wait_for_queue_slots(St_acpm_wait_for_queue_slots s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_achan__rx, int64_t in_achan__acpm__dev, int64_t in_achan__tx, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t next_tx_front) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_val_v0_0, ret; ret = in_ext_ret_0; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } else { ret = in_ext_ret_1; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((ret)) ^ in_ret); }
  return s;
}
