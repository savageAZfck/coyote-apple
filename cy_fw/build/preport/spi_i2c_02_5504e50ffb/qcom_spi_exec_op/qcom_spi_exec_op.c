#include <stdint.h>
#define SPI_MEM_DATA_IN 0
#define SPI_MEM_DATA_OUT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t mem__dev;
  int64_t op__cmd;
  int64_t op__addr;
  int64_t op__data;
  int64_t op;
  int64_t mem;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_qcom_spi_exec_op;
St_qcom_spi_exec_op qcom_spi_exec_op(St_qcom_spi_exec_op s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_mem__dev, int64_t in_op__cmd, int64_t in_op__addr, int64_t in_op__data, int64_t in_op, int64_t in_mem, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_ext_ret_0) { if (in_op__data.dir == SPI_MEM_DATA_IN) { s.ret ^= (((in_ext_ret_1)) ^ in_ret); } else { if (in_op__data.dir == SPI_MEM_DATA_OUT) { s.ret ^= (((in_ext_ret_2)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } else { s.ret ^= (((in_ext_ret_3)) ^ in_ret); }
  return s;
}
