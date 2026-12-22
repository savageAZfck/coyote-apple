#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t mem;
  int64_t op;
  int64_t op__cmd;
  int64_t op__addr;
  int64_t op__dummy;
  int64_t op__data;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_qcom_spi_supports_op;
St_qcom_spi_supports_op qcom_spi_supports_op(St_qcom_spi_supports_op s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_mem, int64_t in_op, int64_t in_op__cmd, int64_t in_op__addr, int64_t in_op__dummy, int64_t in_op__data, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (!in_ext_ret_0) { s.ret ^= (((0)) ^ in_ret); } else { if (in_op__cmd.nbytes != 1 || in_op__cmd.buswidth != 1) { s.ret ^= (((0)) ^ in_ret); } else { if (in_ext_ret_1) { s.ret ^= (((1)) ^ in_ret); } else { s.ret ^= (((((!in_op__addr.nbytes || in_op__addr.buswidth == 1) &&
		(!in_op__dummy.nbytes || in_op__dummy.buswidth == 1) &&
		(!in_op__data.nbytes || in_op__data.buswidth == 1)))) ^ in_ret); } } }
  return s;
}
