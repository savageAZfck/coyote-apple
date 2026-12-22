#include <stdint.h>
#define DW_SPI_DMACR_RDMAE 0
#define DW_SPI_DMACR_TDMAE 0
#define DW_SPI_INT_RXOI 0
#define DW_SPI_INT_RXUI 0
#define DW_SPI_INT_TXOI 0
#define EINVAL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t xfer__tx_buf;
  int64_t dws;
  int64_t xfer__rx_buf;
  int64_t dws__dma_completion;
  int64_t dws__transfer_handler;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_dw_spi_dma_setup;
St_dw_spi_dma_setup dw_spi_dma_setup(St_dw_spi_dma_setup s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_xfer__tx_buf, int64_t in_dws, int64_t in_xfer__rx_buf, int64_t in_dws__dma_completion, int64_t in_dws__transfer_handler, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_imr_v0_0 = 0; int64_t lv_dma_ctrl_v0_1 = 0;  int64_t ret; if (!in_xfer__tx_buf) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { ret = in_ext_ret_0; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { if (in_xfer__rx_buf) { ret = in_ext_ret_1; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else {int64_t lv_dma_ctrl_v1_2 = (DW_SPI_DMACR_TDMAE);  if (in_xfer__rx_buf) {int64_t lv_dma_ctrl_v2_3 = ((lv_dma_ctrl_v1_2) | (DW_SPI_DMACR_RDMAE));   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_imr_v1_4 = (DW_SPI_INT_TXOI);  if (in_xfer__rx_buf) {int64_t lv_imr_v2_5 = ((lv_imr_v1_4) | (DW_SPI_INT_RXUI | DW_SPI_INT_RXOI));   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.dws__transfer_handler ^= (((dw_spi_dma_transfer_handler)) ^ in_dws__transfer_handler); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } } else {int64_t lv_dma_ctrl_v3_6 = (DW_SPI_DMACR_TDMAE);  if (in_xfer__rx_buf) {int64_t lv_dma_ctrl_v4_7 = ((lv_dma_ctrl_v3_6) | (DW_SPI_DMACR_RDMAE));   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_imr_v3_8 = (DW_SPI_INT_TXOI);  if (in_xfer__rx_buf) {int64_t lv_imr_v4_9 = ((lv_imr_v3_8) | (DW_SPI_INT_RXUI | DW_SPI_INT_RXOI));   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.dws__transfer_handler ^= (((dw_spi_dma_transfer_handler)) ^ in_dws__transfer_handler); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } } }
  return s;
}
