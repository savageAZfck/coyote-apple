#include <stdint.h>
#define TEGRA_DMA_BM_FIFO_FULL_ERR 0
#define TEGRA_DMA_MC_SLAVE_ERR 0
#define TEGRA_DMA_MMIO_SLAVE_ERR 0
#define TEGRA_DMA_PERIPH_FIFO_FULL_ERR 0
#define TEGRA_DMA_PERIPH_ID_ERR 0
#define TEGRA_DMA_STREAM_ID_ERR 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tdc__tdma__dev;
  int64_t tdc__id;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
} St_tegra_dma_chan_decode_error;
St_tegra_dma_chan_decode_error tegra_dma_chan_decode_error(St_tegra_dma_chan_decode_error s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tdc__tdma__dev, int64_t in_tdc__id, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5, int64_t err_status) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (((in_ext_ret_0) == (TEGRA_DMA_BM_FIFO_FULL_ERR))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (((in_ext_ret_1) == (TEGRA_DMA_PERIPH_FIFO_FULL_ERR))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (((in_ext_ret_2) == (TEGRA_DMA_PERIPH_ID_ERR))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (((in_ext_ret_3) == (TEGRA_DMA_STREAM_ID_ERR))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (((in_ext_ret_4) == (TEGRA_DMA_MC_SLAVE_ERR))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (((in_ext_ret_5) == (TEGRA_DMA_MMIO_SLAVE_ERR))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } } } } }
  return s;
}
