#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__vc;
  int64_t chan__ld_queue;
  int64_t chan__desc;
  int64_t chan;
  int64_t chan__dev;
  int64_t chan__index;
  int64_t chan__ld_active;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
} St_rz_dmac_issue_pending;
St_rz_dmac_issue_pending rz_dmac_issue_pending(St_rz_dmac_issue_pending s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__vc, int64_t in_chan__ld_queue, int64_t in_chan__desc, int64_t in_chan, int64_t in_chan__dev, int64_t in_chan__index, int64_t in_chan__ld_active, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ;int64_t lv_flags_v0_0 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (!in_ext_ret_0) { desc = in_ext_ret_1; s.chan__desc ^= (((desc)) ^ in_chan__desc); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_ext_ret_2) { if (in_ext_ret_3 < 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { in_ext_ret_4;  } } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
