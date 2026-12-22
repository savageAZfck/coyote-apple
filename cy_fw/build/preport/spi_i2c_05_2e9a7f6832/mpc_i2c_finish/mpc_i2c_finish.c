#include <stdint.h>
#define CCR_MEN 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t i2c__rc;
  int64_t i2c__block;
  int64_t i2c__cntl_bits;
  int64_t i2c;
  int64_t i2c__waitq;
} St_mpc_i2c_finish;
St_mpc_i2c_finish mpc_i2c_finish(St_mpc_i2c_finish s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_i2c__rc, int64_t in_i2c__block, int64_t in_i2c__cntl_bits, int64_t in_i2c, int64_t in_i2c__waitq, int64_t rc) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.i2c__rc ^= (((rc)) ^ in_i2c__rc); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.i2c__block ^= (((0)) ^ in_i2c__block); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.i2c__cntl_bits ^= (((CCR_MEN)) ^ in_i2c__cntl_bits); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
