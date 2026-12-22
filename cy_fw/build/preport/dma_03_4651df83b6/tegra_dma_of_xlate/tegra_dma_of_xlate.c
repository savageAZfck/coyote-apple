#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ofdma__dma_dev;
  int64_t tdc__slave_id;
  int64_t dma_spec__args;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_*tegra_dma_of_xlate;
St_*tegra_dma_of_xlate *tegra_dma_of_xlate(St_*tegra_dma_of_xlate s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ofdma__dma_dev, int64_t in_tdc__slave_id, int64_t in_dma_spec__args, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ; chan = in_ext_ret_0; if (!chan) { s.ret ^= (((0)) ^ in_ret); } else { tdc = in_ext_ret_1; s.tdc__slave_id ^= (((in_dma_spec__args[0])) ^ in_tdc__slave_id); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((chan)) ^ in_ret); }
  return s;
}
