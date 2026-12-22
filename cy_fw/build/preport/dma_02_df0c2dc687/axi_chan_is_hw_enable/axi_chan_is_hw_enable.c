#include <stdint.h>
#define DMAC_CHAN_16 0
#define DMAC_CHAN_BLOCK_SHIFT 0
#define DMAC_CHAN_EN_SHIFT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__chip__dw__hdata__nr_channels;
  int64_t chan__chip;
  int64_t chan__id;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_axi_chan_is_hw_enable;
St_axi_chan_is_hw_enable axi_chan_is_hw_enable(St_axi_chan_is_hw_enable s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__chip__dw__hdata__nr_channels, int64_t in_chan__chip, int64_t in_chan__id, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_val_v0_0 = 0;  if (in_chan__chip__dw__hdata__nr_channels >= DMAC_CHAN_16) {int64_t lv_val_v1_1 = (in_ext_ret_0);   } else {int64_t lv_val_v2_2 = (in_ext_ret_1);   } if (in_chan__id >= DMAC_CHAN_16) { s.ret ^= (((!!(lv_val_v2_2 & ((int64_t)((1 << (in_chan__id)) >> DMAC_CHAN_16) << DMAC_CHAN_BLOCK_SHIFT)))) ^ in_ret); } else { s.ret ^= (((!!(lv_val_v2_2 & ((1 << (in_chan__id)) << DMAC_CHAN_EN_SHIFT)))) ^ in_ret); }
  return s;
}
