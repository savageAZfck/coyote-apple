#include <stdint.h>
#define CW_PER_PAGE_MASK 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t snandc__buf_count;
  int64_t snandc__buf_start;
  int64_t snandc;
  int64_t snandc__regs__cmd;
  int64_t snandc__qspi__cmd;
  int64_t snandc__regs__addr0;
  int64_t snandc__qspi__addr1;
  int64_t snandc__regs__addr1;
  int64_t snandc__qspi__addr2;
  int64_t snandc__regs__cfg0;
  int64_t snandc__cfg0_raw;
  int64_t snandc__regs__cfg1;
  int64_t snandc__cfg1_raw;
  int64_t snandc__regs__exec;
  int64_t snandc__dev;
  int64_t ext_ret_0;
} St_qcom_spi_block_erase;
St_qcom_spi_block_erase qcom_spi_block_erase(St_qcom_spi_block_erase s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_snandc__buf_count, int64_t in_snandc__buf_start, int64_t in_snandc, int64_t in_snandc__regs__cmd, int64_t in_snandc__qspi__cmd, int64_t in_snandc__regs__addr0, int64_t in_snandc__qspi__addr1, int64_t in_snandc__regs__addr1, int64_t in_snandc__qspi__addr2, int64_t in_snandc__regs__cfg0, int64_t in_snandc__cfg0_raw, int64_t in_snandc__regs__cfg1, int64_t in_snandc__cfg1_raw, int64_t in_snandc__regs__exec, int64_t in_snandc__dev, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; int64_t ret; s.snandc__buf_count ^= (((0)) ^ in_snandc__buf_count); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__buf_start ^= (((0)) ^ in_snandc__buf_start); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.snandc__regs__cmd ^= (((in_snandc__qspi__cmd)) ^ in_snandc__regs__cmd); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__addr0 ^= (((in_snandc__qspi__addr1)) ^ in_snandc__regs__addr0); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__addr1 ^= (((in_snandc__qspi__addr2)) ^ in_snandc__regs__addr1); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__cfg0 ^= (((((in_snandc__cfg0_raw & ~CW_PER_PAGE_MASK) |
					 ((0) & (CW_PER_PAGE_MASK) )))) ^ in_snandc__regs__cfg0); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__cfg1 ^= ((((in_snandc__cfg1_raw))) ^ in_snandc__regs__cfg1); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__exec ^= ((((1))) ^ in_snandc__regs__exec); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); ret = in_ext_ret_0; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); }
  return s;
}
