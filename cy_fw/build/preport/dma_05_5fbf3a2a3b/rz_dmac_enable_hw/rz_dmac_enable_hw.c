#include <stdint.h>
#define CHCTRL_SETEN 0
#define CHSTAT_EN 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t channel__vc__chan__dev;
  int64_t channel__index;
  int64_t channel;
  int64_t channel__lmdesc;
  int64_t channel__chctrl;
  int64_t channel__chcfg;
  int64_t ext_ret_0;
} St_rz_dmac_enable_hw;
St_rz_dmac_enable_hw rz_dmac_enable_hw(St_rz_dmac_enable_hw s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_channel__vc__chan__dev, int64_t in_channel__index, int64_t in_channel, int64_t in_channel__lmdesc, int64_t in_channel__chctrl, int64_t in_channel__chcfg, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_nxla_v0_0 = 0; int64_t lv_chctrl_v0_1 = 0; int64_t lv_chstat_v0_2 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_nxla_v1_3 = (in_channel__lmdesc.base_dma +
		(sizeof(struct rz_lmdesc) * (in_channel__lmdesc.head -
					     in_channel__lmdesc.base))); int64_t lv_chstat_v1_4 = (in_ext_ret_0);  if (!(lv_chstat_v1_4 & CHSTAT_EN)) {int64_t lv_chctrl_v1_5 = ((in_channel__chctrl | CHCTRL_SETEN));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
