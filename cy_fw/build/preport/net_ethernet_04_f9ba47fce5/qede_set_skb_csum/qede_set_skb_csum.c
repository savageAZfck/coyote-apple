#include <stdint.h>
#define CHECKSUM_UNNECESSARY 0
#define QEDE_CSUM_UNNECESSARY 0
#define QEDE_TUNN_CSUM_UNNECESSARY 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t skb;
  int64_t skb__ip_summed;
  int64_t skb__csum_level;
  int64_t skb__encapsulation;
} St_qede_set_skb_csum;
St_qede_set_skb_csum qede_set_skb_csum(St_qede_set_skb_csum s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_skb, int64_t in_skb__ip_summed, int64_t in_skb__csum_level, int64_t in_skb__encapsulation, int64_t csum_flag) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (csum_flag & QEDE_CSUM_UNNECESSARY) { s.skb__ip_summed ^= (((CHECKSUM_UNNECESSARY)) ^ in_skb__ip_summed);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (csum_flag & QEDE_TUNN_CSUM_UNNECESSARY) { s.skb__csum_level ^= (((1)) ^ in_skb__csum_level); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.skb__encapsulation ^= (((1)) ^ in_skb__encapsulation); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
