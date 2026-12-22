#include <stdint.h>
#define CW_PER_PAGE_MASK 0
#define NANDC_STEP_SIZE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t snandc__qspi__num_cw;
  int64_t snandc__cfg0;
  int64_t snandc__cfg1;
  int64_t snandc__ecc_bch_cfg;
  int64_t snandc__ecc_buf_cfg;
  int64_t snandc__cw_size;
  int64_t oob_buf;
  int64_t snandc__qspi__data_buf;
  int64_t snandc__buf_count;
  int64_t snandc__buf_start;
  int64_t snandc;
  int64_t snandc__regs__addr0;
  int64_t snandc__qspi__addr1;
  int64_t snandc__regs__addr1;
  int64_t snandc__qspi__addr2;
  int64_t snandc__regs__cmd;
  int64_t snandc__qspi__cmd;
  int64_t snandc__regs__cfg0;
  int64_t snandc__regs__cfg1;
  int64_t snandc__regs__ecc_bch_cfg;
  int64_t snandc__regs__ecc_buf_cfg;
  int64_t snandc__regs__exec;
  int64_t snandc__qspi__mtd__oobavail;
  int64_t snandc__data_buffer;
  int64_t snandc__cw_data;
  int64_t snandc__qspi__mtd;
  int64_t snandc__dev;
  int64_t ext_ret_0;
} St_qcom_spi_program_oob;
St_qcom_spi_program_oob qcom_spi_program_oob(St_qcom_spi_program_oob s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_snandc__qspi__num_cw, int64_t in_snandc__cfg0, int64_t in_snandc__cfg1, int64_t in_snandc__ecc_bch_cfg, int64_t in_snandc__ecc_buf_cfg, int64_t in_snandc__cw_size, int64_t in_oob_buf, int64_t in_snandc__qspi__data_buf, int64_t in_snandc__buf_count, int64_t in_snandc__buf_start, int64_t in_snandc, int64_t in_snandc__regs__addr0, int64_t in_snandc__qspi__addr1, int64_t in_snandc__regs__addr1, int64_t in_snandc__qspi__addr2, int64_t in_snandc__regs__cmd, int64_t in_snandc__qspi__cmd, int64_t in_snandc__regs__cfg0, int64_t in_snandc__regs__cfg1, int64_t in_snandc__regs__ecc_bch_cfg, int64_t in_snandc__regs__ecc_buf_cfg, int64_t in_snandc__regs__exec, int64_t in_snandc__qspi__mtd__oobavail, int64_t in_snandc__data_buffer, int64_t in_snandc__cw_data, int64_t in_snandc__qspi__mtd, int64_t in_snandc__dev, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; int64_t ret, col, data_size, oob_size;int64_t lv_num_cw_v0_0 = in_snandc__qspi__num_cw; int64_t lv_cfg0_v0_1 = 0; int64_t lv_cfg1_v0_2 = 0; int64_t lv_ecc_bch_cfg_v0_3 = 0; int64_t lv_ecc_buf_cfg_v0_4 = 0; int64_t lv_cfg0_v1_5 = ((in_snandc__cfg0 & ~CW_PER_PAGE_MASK) |
	       ((0) & (CW_PER_PAGE_MASK) )); int64_t lv_cfg1_v1_6 = (in_snandc__cfg1); int64_t lv_ecc_bch_cfg_v1_7 = (in_snandc__ecc_bch_cfg); int64_t lv_ecc_buf_cfg_v1_8 = (in_snandc__ecc_buf_cfg);  col = in_snandc__cw_size * (lv_num_cw_v0_0 - 1); s.oob_buf ^= (((in_snandc__qspi__data_buf)) ^ in_oob_buf); s.snandc__buf_count ^= (((0)) ^ in_snandc__buf_count); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__buf_start ^= (((0)) ^ in_snandc__buf_start); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.snandc__regs__addr0 ^= ((((in_snandc__qspi__addr1 | (col)))) ^ in_snandc__regs__addr0); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__addr1 ^= (((in_snandc__qspi__addr2)) ^ in_snandc__regs__addr1); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__cmd ^= (((in_snandc__qspi__cmd)) ^ in_snandc__regs__cmd); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__cfg0 ^= ((((lv_cfg0_v1_5))) ^ in_snandc__regs__cfg0); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__cfg1 ^= ((((lv_cfg1_v1_6))) ^ in_snandc__regs__cfg1); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__ecc_bch_cfg ^= ((((lv_ecc_bch_cfg_v1_7))) ^ in_snandc__regs__ecc_bch_cfg); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__ecc_buf_cfg ^= ((((lv_ecc_buf_cfg_v1_8))) ^ in_snandc__regs__ecc_buf_cfg); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__exec ^= ((((1))) ^ in_snandc__regs__exec); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); data_size = NANDC_STEP_SIZE - ((lv_num_cw_v0_0 - 1) << 2); oob_size = in_snandc__qspi__mtd__oobavail; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); ret = in_ext_ret_0; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); }
  return s;
}
