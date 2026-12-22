#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t bd__data;
  int64_t bd__page_offset;
  int64_t rxq__rx_buf_seg_size;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_qede_build_skb;
St_qede_build_skb qede_build_skb(St_qede_build_skb s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_bd__data, int64_t in_bd__page_offset, int64_t in_rxq__rx_buf_seg_size, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t len, int64_t pad) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; buf = in_ext_ret_0 + in_bd__page_offset; skb = in_ext_ret_1; if ((!skb)) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((skb)) ^ in_ret); }
  return s;
}
