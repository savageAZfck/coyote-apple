#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t skb;
  int64_t th__check;
  int64_t skb__len;
  int64_t skb__saddr;
  int64_t skb__daddr;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_qede_gro_ipv6_csum;
St_qede_gro_ipv6_csum qede_gro_ipv6_csum(St_qede_gro_ipv6_csum s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_skb, int64_t in_th__check, int64_t in_skb__len, int64_t in_skb__saddr, int64_t in_skb__daddr, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); th = in_ext_ret_0; s.th__check ^= (((~in_ext_ret_2)) ^ in_th__check); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
