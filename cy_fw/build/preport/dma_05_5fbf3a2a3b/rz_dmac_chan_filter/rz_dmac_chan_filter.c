#include <stdint.h>
#define CHCFG_MASK 0
#define MID_RID_MASK 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__mid_rid;
  int64_t arg__args;
  int64_t chan__chcfg;
  int64_t chan__modules;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
} St_rz_dmac_chan_filter;
St_rz_dmac_chan_filter rz_dmac_chan_filter(St_rz_dmac_chan_filter s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__mid_rid, int64_t in_arg__args, int64_t in_chan__chcfg, int64_t in_chan__modules, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ;int64_t lv_ch_cfg_v0_0 = 0;  s.chan__mid_rid ^= (((in_arg__args[0] & MID_RID_MASK)) ^ in_chan__mid_rid); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);int64_t lv_ch_cfg_v1_1 = ((in_arg__args[0] & CHCFG_MASK) >> 10);  s.chan__chcfg ^= (((in_ext_ret_0 | in_ext_ret_1 |
			 in_ext_ret_2 | in_ext_ret_3)) ^ in_chan__chcfg); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((!in_ext_ret_4)) ^ in_ret);
  return s;
}
