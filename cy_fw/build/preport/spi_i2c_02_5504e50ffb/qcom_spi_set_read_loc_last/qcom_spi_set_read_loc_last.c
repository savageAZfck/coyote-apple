#include <stdint.h>
#define NAND_READ_LOCATION_LAST_CW_0 0
#define NAND_READ_LOCATION_LAST_CW_1 0
#define NAND_READ_LOCATION_LAST_CW_2 0
#define NAND_READ_LOCATION_LAST_CW_3 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t snandc__regs__read_location_last0;
  int64_t snandc__regs__read_location_last1;
  int64_t snandc__regs__read_location_last2;
  int64_t snandc__regs__read_location_last3;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_qcom_spi_set_read_loc_last;
St_qcom_spi_set_read_loc_last qcom_spi_set_read_loc_last(St_qcom_spi_set_read_loc_last s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_snandc__regs__read_location_last0, int64_t in_snandc__regs__read_location_last1, int64_t in_snandc__regs__read_location_last2, int64_t in_snandc__regs__read_location_last3, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t reg, int64_t cw_offset, int64_t read_size, int64_t is_last_read_loc) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_locreg_val_v0_0 = 0; int64_t lv_val_v0_1 = in_ext_ret_0 |
		  in_ext_ret_1 |
		  in_ext_ret_2; int64_t lv_locreg_val_v1_2 = ((lv_val_v0_1));  if (reg == NAND_READ_LOCATION_LAST_CW_0) { s.snandc__regs__read_location_last0 ^= (((lv_locreg_val_v1_2)) ^ in_snandc__regs__read_location_last0);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else if(reg == NAND_READ_LOCATION_LAST_CW_1)
		s.snandc__regs__read_location_last1 ^= (((lv_locreg_val_v1_2)) ^ in_snandc__regs__read_location_last1); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else if(reg == NAND_READ_LOCATION_LAST_CW_2)
		s.snandc__regs__read_location_last2 ^= (((lv_locreg_val_v1_2)) ^ in_snandc__regs__read_location_last2); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else if(reg == NAND_READ_LOCATION_LAST_CW_3)
		s.snandc__regs__read_location_last3 ^= (((lv_locreg_val_v1_2)) ^ in_snandc__regs__read_location_last3); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); 
  return s;
}
