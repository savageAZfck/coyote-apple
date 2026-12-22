#include <stdint.h>
#define NETIF_F_RXALL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t rx_ring;
  int64_t rx_desc;
  int64_t rx_ring__features;
  int64_t skb;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_wx_cleanup_headers;
St_wx_cleanup_headers wx_cleanup_headers(St_wx_cleanup_headers s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_rx_ring, int64_t in_rx_desc, int64_t in_rx_ring__features, int64_t in_skb, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (!in_rx_ring ||
	    (in_ext_ret_0 &&
		     !(in_rx_ring__features & NETIF_F_RXALL))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((1)) ^ in_ret); } else { if (!in_ext_ret_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_ext_ret_2) { s.ret ^= (((1)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
