#include <stdint.h>
#define MPC_I2C_CLOCK_PRESERVE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t i2c__dev;
  int64_t i2c__base;
  int64_t node;
  int64_t i2c__real_clk;
  int64_t ext_ret_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
} St_mpc_i2c_setup_8xxx;
St_mpc_i2c_setup_8xxx mpc_i2c_setup_8xxx(St_mpc_i2c_setup_8xxx s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_i2c__dev, int64_t in_i2c__base, int64_t in_node, int64_t in_i2c__real_clk, int64_t in_ext_ret_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_out_1, int64_t in_mmio_addr_1, int64_t clock) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t ret, fdr; if (clock == MPC_I2C_CLOCK_PRESERVE) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { ret = in_ext_ret_0; fdr = (ret >= 0) ? ret : 0x1031; s.mmio_out_0 ^= (((fdr & 0xff)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmio_out_1 ^= ((((fdr >> 8) & 0xff)) ^ in_mmio_out_1); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); if (ret >= 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } }
  return s;
}
