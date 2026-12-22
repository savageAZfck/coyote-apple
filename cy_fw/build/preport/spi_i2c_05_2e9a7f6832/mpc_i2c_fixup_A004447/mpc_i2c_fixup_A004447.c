#include <stdint.h>
#define CSR_MAL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t i2c;
  int64_t i2c__dev;
  int64_t i2c__base;
  int64_t ext_ret_0;
  int64_t mmio_in_0;
  int64_t ext_ret_1;
  int64_t mmio_in_1;
  int64_t ext_ret_2;
  int64_t mmio_in_2;
  int64_t ext_ret_3;
} St_mpc_i2c_fixup_A004447;
St_mpc_i2c_fixup_A004447 mpc_i2c_fixup_A004447(St_mpc_i2c_fixup_A004447 s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_i2c, int64_t in_i2c__dev, int64_t in_i2c__base, int64_t in_ext_ret_0, int64_t in_mmio_in_0, int64_t in_ext_ret_1, int64_t in_mmio_in_1, int64_t in_ext_ret_2, int64_t in_mmio_in_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t ret;int64_t lv_val_v0_0 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); ret = in_ext_ret_0; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_val_v1_1 = (in_mmio_in_0);  if (lv_val_v1_1 & CSR_MAL) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); ret = in_ext_ret_1; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_val_v2_2 = (in_mmio_in_1);  ret = in_ext_ret_2; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } } else {int64_t lv_val_v3_3 = (in_mmio_in_2);  ret = in_ext_ret_3; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } }
  return s;
}
