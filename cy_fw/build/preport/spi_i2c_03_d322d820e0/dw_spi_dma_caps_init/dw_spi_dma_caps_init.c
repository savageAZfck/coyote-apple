#include <stdint.h>
#define DMA_DEV_TO_MEM 0
#define DMA_MEM_TO_DEV 0
#define ENXIO 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dws__txchan;
  int64_t dws__rxchan;
  int64_t dws__dma_sg_burst;
  int64_t dws__dma_addr_widths;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_dw_spi_dma_caps_init;
St_dw_spi_dma_caps_init dw_spi_dma_caps_init(St_dw_spi_dma_caps_init s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dws__txchan, int64_t in_dws__rxchan, int64_t in_dws__dma_sg_burst, int64_t in_dws__dma_addr_widths, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

struct dma_slave_caps tx, rx; int64_t ret; ret = in_ext_ret_0; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { ret = in_ext_ret_1; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { if (!(tx.directions & (1 << (DMA_MEM_TO_DEV)) &&
	      rx.directions & (1 << (DMA_DEV_TO_MEM)))) { s.ret ^= (((-ENXIO)) ^ in_ret); } else { if (tx.max_sg_burst > 0 && rx.max_sg_burst > 0) { s.dws__dma_sg_burst ^= (((in_ext_ret_2)) ^ in_dws__dma_sg_burst);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else if(tx.max_sg_burst > 0)
		s.dws__dma_sg_burst ^= (((tx.max_sg_burst)) ^ in_dws__dma_sg_burst); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else if(rx.max_sg_burst > 0)
		s.dws__dma_sg_burst ^= (((rx.max_sg_burst)) ^ in_dws__dma_sg_burst); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else
		s.dws__dma_sg_burst ^= (((0)) ^ in_dws__dma_sg_burst); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.dws__dma_addr_widths ^= (((tx.dst_addr_widths & rx.src_addr_widths)) ^ in_dws__dma_addr_widths); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } } }
  return s;
}
