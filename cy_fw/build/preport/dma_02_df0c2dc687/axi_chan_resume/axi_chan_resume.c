#include <stdint.h>
#define DMAC_CHAN_16 0
#define DMAC_CHAN_BLOCK_SHIFT 0
#define DMAC_CHAN_SUSP2_SHIFT 0
#define DMAC_CHAN_SUSP2_WE_SHIFT 0
#define DMAC_CHAN_SUSP_SHIFT 0
#define DMAC_CHAN_SUSP_WE_SHIFT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__chip__dw__hdata__nr_channels;
  int64_t chan__chip;
  int64_t chan__id;
  int64_t chan__chip__dw__hdata__reg_map_8_channels;
  int64_t chan__is_paused;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_axi_chan_resume;
St_axi_chan_resume axi_chan_resume(St_axi_chan_resume s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__chip__dw__hdata__nr_channels, int64_t in_chan__chip, int64_t in_chan__id, int64_t in_chan__chip__dw__hdata__reg_map_8_channels, int64_t in_chan__is_paused, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_val_v0_0 = 0;  if (in_chan__chip__dw__hdata__nr_channels >= DMAC_CHAN_16) {int64_t lv_val_v1_1 = (in_ext_ret_0);  if (in_chan__id >= DMAC_CHAN_16) {int64_t lv_val_v2_2 = ((lv_val_v1_1) & (~((int64_t)((1 << (in_chan__id)) >> DMAC_CHAN_16)
				<< (DMAC_CHAN_SUSP2_SHIFT + DMAC_CHAN_BLOCK_SHIFT)))); int64_t lv_val_v3_3 = ((lv_val_v2_2) | (((int64_t)((1 << (in_chan__id)) >> DMAC_CHAN_16)
				<< (DMAC_CHAN_SUSP2_WE_SHIFT + DMAC_CHAN_BLOCK_SHIFT))));   } else {int64_t lv_val_v4_4 = ((lv_val_v3_3) & (~((1 << (in_chan__id)) << DMAC_CHAN_SUSP2_SHIFT))); int64_t lv_val_v5_5 = ((lv_val_v4_4) | (((1 << (in_chan__id)) << DMAC_CHAN_SUSP2_WE_SHIFT)));   } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (in_chan__chip__dw__hdata__reg_map_8_channels) {int64_t lv_val_v6_6 = (in_ext_ret_1); int64_t lv_val_v7_7 = ((lv_val_v6_6) & (~((1 << (in_chan__id)) << DMAC_CHAN_SUSP_SHIFT))); int64_t lv_val_v8_8 = ((lv_val_v7_7) | (((1 << (in_chan__id)) << DMAC_CHAN_SUSP_WE_SHIFT)));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else {int64_t lv_val_v9_9 = (in_ext_ret_2); int64_t lv_val_v10_10 = ((lv_val_v9_9) & (~((1 << (in_chan__id)) << DMAC_CHAN_SUSP2_SHIFT))); int64_t lv_val_v11_11 = ((lv_val_v10_10) | (((1 << (in_chan__id)) << DMAC_CHAN_SUSP2_WE_SHIFT)));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } s.chan__is_paused ^= (((0)) ^ in_chan__is_paused); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); 
  return s;
}
