#include <stdint.h>
#define CW_PER_PAGE_MASK 0
#define ECC_CFG_ECC_DISABLE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t snandc__qspi__num_cw;
  int64_t snandc;
  int64_t snandc__cw_size;
  int64_t snandc__data_buffer;
  int64_t snandc__regs__addr0;
  int64_t snandc__qspi__addr1;
  int64_t snandc__regs__addr1;
  int64_t snandc__qspi__addr2;
  int64_t snandc__cfg0_raw;
  int64_t snandc__cfg1_raw;
  int64_t snandc__regs__cmd;
  int64_t snandc__qspi__cmd;
  int64_t snandc__regs__cfg0;
  int64_t snandc__regs__cfg1;
  int64_t snandc__regs__ecc_bch_cfg;
  int64_t snandc__regs__exec;
  int64_t snandc__dev;
  int64_t snandc__writesize;
  int64_t op__data;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_qcom_spi_read_last_cw;
St_qcom_spi_read_last_cw qcom_spi_read_last_cw(St_qcom_spi_read_last_cw s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_snandc__qspi__num_cw, int64_t in_snandc, int64_t in_snandc__cw_size, int64_t in_snandc__data_buffer, int64_t in_snandc__regs__addr0, int64_t in_snandc__qspi__addr1, int64_t in_snandc__regs__addr1, int64_t in_snandc__qspi__addr2, int64_t in_snandc__cfg0_raw, int64_t in_snandc__cfg1_raw, int64_t in_snandc__regs__cmd, int64_t in_snandc__qspi__cmd, int64_t in_snandc__regs__cfg0, int64_t in_snandc__regs__cfg1, int64_t in_snandc__regs__ecc_bch_cfg, int64_t in_snandc__regs__exec, int64_t in_snandc__dev, int64_t in_snandc__writesize, int64_t in_op__data, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; int64_t lv_size_v0_0, ret = 0;int64_t lv_col_v0_1 = 0; int64_t lv_bbpos_v0_2 = 0; int64_t lv_cfg0_v0_3 = 0; int64_t lv_cfg1_v0_4 = 0; int64_t lv_ecc_bch_cfg_v0_5 = 0; int64_t lv_num_cw_v0_6 = in_snandc__qspi__num_cw;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_size_v1_7 = (in_snandc__cw_size); int64_t lv_col_v1_8 = (in_snandc__cw_size * (lv_num_cw_v0_6 - 1));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.snandc__regs__addr0 ^= ((((in_snandc__qspi__addr1 | (lv_col_v1_8)))) ^ in_snandc__regs__addr0); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__addr1 ^= (((in_snandc__qspi__addr2)) ^ in_snandc__regs__addr1); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);int64_t lv_cfg0_v1_9 = ((in_snandc__cfg0_raw & ~CW_PER_PAGE_MASK) |
	       ((0) & (CW_PER_PAGE_MASK) )); int64_t lv_cfg1_v1_10 = (in_snandc__cfg1_raw); int64_t lv_ecc_bch_cfg_v1_11 = (ECC_CFG_ECC_DISABLE);  s.snandc__regs__cmd ^= (((in_snandc__qspi__cmd)) ^ in_snandc__regs__cmd); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__cfg0 ^= ((((lv_cfg0_v1_9))) ^ in_snandc__regs__cfg0); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__cfg1 ^= ((((lv_cfg1_v1_10))) ^ in_snandc__regs__cfg1); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__ecc_bch_cfg ^= ((((lv_ecc_bch_cfg_v1_11))) ^ in_snandc__regs__ecc_bch_cfg); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__exec ^= ((((1))) ^ in_snandc__regs__exec); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); ret = in_ext_ret_0; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } else { ret = in_ext_ret_1; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else {int64_t lv_bbpos_v1_12 = (in_snandc__writesize - in_snandc__cw_size * (lv_num_cw_v0_6 - 1));  in_snandc__data_buffer[lv_bbpos_v1_12 + 1] = in_snandc__data_buffer[lv_bbpos_v1_12]; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } }
  return s;
}
