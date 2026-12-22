#include <stdint.h>
#define CLK_CNTR_INIT_VAL_VEC 0
#define CLK_CNTR_INIT_VAL_VEC_MASK 0
#define FEA_STATUS_DEV_ADDR 0
#define FEA_STATUS_DEV_ADDR_MASK 0
#define LOAD_CLK_CNTR_INIT_EN 0
#define SPI_CFG 0
#define SPI_NUM_ADDR 0
#define SPI_WAIT_CNT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t snandc__regs__spi_cfg;
  int64_t snandc__regs__num_addr_cycle;
  int64_t snandc__regs__busy_wait_cnt;
  int64_t snandc;
  int64_t snandc__dev;
  int64_t ext_ret_0;
} St_qcom_spi_init;
St_qcom_spi_init qcom_spi_init(St_qcom_spi_init s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_snandc__regs__spi_cfg, int64_t in_snandc__regs__num_addr_cycle, int64_t in_snandc__regs__busy_wait_cnt, int64_t in_snandc, int64_t in_snandc__dev, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_snand_cfg_val_v0_0 = 0x0;  int64_t ret;int64_t lv_snand_cfg_val_v1_1 = (((CLK_CNTR_INIT_VAL_VEC) & (CLK_CNTR_INIT_VAL_VEC_MASK) ) |
			((0) & (LOAD_CLK_CNTR_INIT_EN) ) |
			((FEA_STATUS_DEV_ADDR) & (FEA_STATUS_DEV_ADDR_MASK) ) |
			((0) & (SPI_CFG) ));  s.snandc__regs__spi_cfg ^= ((((lv_snand_cfg_val_v1_1))) ^ in_snandc__regs__spi_cfg); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__num_addr_cycle ^= ((((SPI_NUM_ADDR))) ^ in_snandc__regs__num_addr_cycle); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.snandc__regs__busy_wait_cnt ^= ((((SPI_WAIT_CNT))) ^ in_snandc__regs__busy_wait_cnt); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_snand_cfg_val_v2_2 = ((lv_snand_cfg_val_v1_1) & (~LOAD_CLK_CNTR_INIT_EN));  s.snandc__regs__spi_cfg ^= ((((lv_snand_cfg_val_v2_2))) ^ in_snandc__regs__spi_cfg); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); ret = in_ext_ret_0; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } else { s.ret ^= (((ret)) ^ in_ret); }
  return s;
}
