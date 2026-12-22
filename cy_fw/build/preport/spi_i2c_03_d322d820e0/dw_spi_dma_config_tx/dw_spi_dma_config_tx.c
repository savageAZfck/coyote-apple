#include <stdint.h>
#define DMA_MEM_TO_DEV 0
#define DMA_SLAVE_BUSWIDTH_4_BYTES 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dws__dma_addr;
  int64_t dws__txburst;
  int64_t dws__n_bytes;
  int64_t dws__txchan;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_dw_spi_dma_config_tx;
St_dw_spi_dma_config_tx dw_spi_dma_config_tx(St_dw_spi_dma_config_tx s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dws__dma_addr, int64_t in_dws__txburst, int64_t in_dws__n_bytes, int64_t in_dws__txchan, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

struct dma_slave_config txconf; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); txconf.direction = DMA_MEM_TO_DEV; txconf.dst_addr = in_dws__dma_addr; txconf.dst_maxburst = in_dws__txburst; txconf.src_addr_width = DMA_SLAVE_BUSWIDTH_4_BYTES; txconf.dst_addr_width = in_ext_ret_0; txconf.device_fc = 0; s.ret ^= (((in_ext_ret_1)) ^ in_ret);
  return s;
}
