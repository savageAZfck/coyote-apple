#include <stdint.h>
#define NAND_READ_LOCATION_0 0
#define NAND_READ_LOCATION_LAST_CW_0 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t snandc__qspi__num_cw;
  int64_t snandc;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_qcom_spi_set_read_loc;
St_qcom_spi_set_read_loc qcom_spi_set_read_loc(St_qcom_spi_set_read_loc s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_snandc__qspi__num_cw, int64_t in_snandc, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t cw, int64_t reg, int64_t cw_offset, int64_t read_size, int64_t is_last_read_loc) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_reg_base_v0_0 = NAND_READ_LOCATION_0; int64_t lv_num_cw_v0_1 = in_snandc__qspi__num_cw;  if (cw == (lv_num_cw_v0_1 - 1)) {int64_t lv_reg_base_v1_2 = (NAND_READ_LOCATION_LAST_CW_0);   } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_reg_base_v2_3 = ((lv_reg_base_v1_2) + (reg * 4));  if (cw == (lv_num_cw_v0_1 - 1)) { s.ret ^= (((in_ext_ret_0)) ^ in_ret); } else { s.ret ^= (((in_ext_ret_1)) ^ in_ret); }
  return s;
}
