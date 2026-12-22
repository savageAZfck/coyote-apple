#include <stdint.h>
#define DMA_DEV_TO_MEM 0
#define DMA_SLAVE_BUSWIDTH_4_BYTES 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dws__dma_addr;
  int64_t dws__rxburst;
  int64_t dws__n_bytes;
  int64_t dws__rxchan;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_dw_spi_dma_config_rx;
St_dw_spi_dma_config_rx dw_spi_dma_config_rx(St_dw_spi_dma_config_rx s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dws__dma_addr, int64_t in_dws__rxburst, int64_t in_dws__n_bytes, int64_t in_dws__rxchan, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

struct dma_slave_config rxconf; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); rxconf.direction = DMA_DEV_TO_MEM; rxconf.src_addr = in_dws__dma_addr; rxconf.src_maxburst = in_dws__rxburst; rxconf.dst_addr_width = DMA_SLAVE_BUSWIDTH_4_BYTES; rxconf.src_addr_width = in_ext_ret_0; rxconf.device_fc = 0; s.ret ^= (((in_ext_ret_1)) ^ in_ret);
  return s;
}
