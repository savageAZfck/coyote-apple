#include <stdint.h>
#define ENOMEM 0
#define RING_F_RSS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t wx;
  int64_t wx__is_virtfn;
  int64_t wx__pdev__dev;
  int64_t wx__flags;
  int64_t wx__ring_feature;
  int64_t wx__msi_enabled;
  int64_t wx__irq;
  int64_t wx__num_q_vectors;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_wx_set_interrupt_capability;
St_wx_set_interrupt_capability wx_set_interrupt_capability(St_wx_set_interrupt_capability s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_wx, int64_t in_wx__is_virtfn, int64_t in_wx__pdev__dev, int64_t in_wx__flags, int64_t in_wx__ring_feature, int64_t in_wx__msi_enabled, int64_t in_wx__irq, int64_t in_wx__num_q_vectors, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; int64_t lv_nvecs_v0_0, ret; ret = in_ext_ret_0; if (ret == 0 || (ret == -ENOMEM) || in_wx__is_virtfn) { s.ret ^= (((ret)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); in_wx__ring_feature[RING_F_RSS].limit = 1; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_nvecs_v1_1 = (1); int64_t lv_nvecs_v2_2 = (in_ext_ret_1);  if (lv_nvecs_v2_2 == 1) { if (in_wx__msi_enabled) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { in_ext_ret_2;  } s.wx__irq ^= (((in_ext_ret_3)) ^ in_wx__irq); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.wx__num_q_vectors ^= (((1)) ^ in_wx__num_q_vectors); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((lv_nvecs_v2_2)) ^ in_ret); } }
  return s;
}
