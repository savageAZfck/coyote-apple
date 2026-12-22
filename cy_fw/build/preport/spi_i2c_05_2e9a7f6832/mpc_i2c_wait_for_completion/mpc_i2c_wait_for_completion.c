#include <stdint.h>
#define ETIMEDOUT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t i2c__waitq;
  int64_t i2c__block;
  int64_t i2c__adap;
  int64_t ext_ret_0;
} St_mpc_i2c_wait_for_completion;
St_mpc_i2c_wait_for_completion mpc_i2c_wait_for_completion(St_mpc_i2c_wait_for_completion s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_i2c__waitq, int64_t in_i2c__block, int64_t in_i2c__adap, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_time_left_v0_0 = 0; int64_t lv_time_left_v1_1 = (in_ext_ret_0);  if (!lv_time_left_v1_1) { s.ret ^= (((-ETIMEDOUT)) ^ in_ret); } else { if (lv_time_left_v1_1 < 0) { s.ret ^= (((lv_time_left_v1_1)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
