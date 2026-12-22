#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t snandc__qspi__page_rw;
  int64_t snandc__qspi__raw_rw;
  int64_t snandc;
  int64_t op;
  int64_t snandc__qspi__oob_rw;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_qcom_spi_read_page;
St_qcom_spi_read_page qcom_spi_read_page(St_qcom_spi_read_page s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_snandc__qspi__page_rw, int64_t in_snandc__qspi__raw_rw, int64_t in_snandc, int64_t in_op, int64_t in_snandc__qspi__oob_rw, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (in_snandc__qspi__page_rw && in_snandc__qspi__raw_rw) { s.ret ^= (((in_ext_ret_0)) ^ in_ret); } else { if (in_snandc__qspi__page_rw) { s.ret ^= (((in_ext_ret_1)) ^ in_ret); } else { if (in_snandc__qspi__oob_rw && in_snandc__qspi__raw_rw) { s.ret ^= (((in_ext_ret_2)) ^ in_ret); } else { if (in_snandc__qspi__oob_rw) { s.ret ^= (((in_ext_ret_3)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } }
  return s;
}
