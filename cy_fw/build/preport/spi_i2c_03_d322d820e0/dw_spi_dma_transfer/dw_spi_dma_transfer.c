#include <stdint.h>
#define EINPROGRESS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t xfer__tx_sg;
  int64_t xfer__rx_sg;
  int64_t dws__dma_sg_burst;
  int64_t xfer__rx_buf;
  int64_t dws;
  int64_t xfer;
  int64_t dws__ctlr__cur_msg__status;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
} St_dw_spi_dma_transfer;
St_dw_spi_dma_transfer dw_spi_dma_transfer(St_dw_spi_dma_transfer s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_xfer__tx_sg, int64_t in_xfer__rx_sg, int64_t in_dws__dma_sg_burst, int64_t in_xfer__rx_buf, int64_t in_dws, int64_t in_xfer, int64_t in_dws__ctlr__cur_msg__status, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_nents_v0_0 = 0;  int64_t ret;int64_t lv_nents_v1_1 = (in_ext_ret_0);  if (!in_dws__dma_sg_burst || !in_xfer__rx_buf || lv_nents_v1_1 <= in_dws__dma_sg_burst) { ret = in_ext_ret_1;  } else { ret = in_ext_ret_2;  } if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { if (in_dws__ctlr__cur_msg__status == -EINPROGRESS) { ret = in_ext_ret_3; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { if (in_xfer__rx_buf && in_dws__ctlr__cur_msg__status == -EINPROGRESS) { ret = in_ext_ret_4;  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((ret)) ^ in_ret); } } else { if (in_xfer__rx_buf && in_dws__ctlr__cur_msg__status == -EINPROGRESS) { ret = in_ext_ret_4;  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((ret)) ^ in_ret); } }
  return s;
}
