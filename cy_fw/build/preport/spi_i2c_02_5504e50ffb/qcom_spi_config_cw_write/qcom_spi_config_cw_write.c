#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t snandc;
  int64_t snandc__regs__cmd;
  int64_t snandc__regs__exec;
  int64_t snandc__regs__clrflashstatus;
  int64_t snandc__regs__clrreadstatus;
} St_qcom_spi_config_cw_write;
St_qcom_spi_config_cw_write qcom_spi_config_cw_write(St_qcom_spi_config_cw_write s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_snandc, int64_t in_snandc__regs__cmd, int64_t in_snandc__regs__exec, int64_t in_snandc__regs__clrflashstatus, int64_t in_snandc__regs__clrreadstatus) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
