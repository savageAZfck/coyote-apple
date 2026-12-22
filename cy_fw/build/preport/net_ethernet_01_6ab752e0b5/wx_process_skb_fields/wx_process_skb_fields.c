#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t rx_ring__flags;
  int64_t rx_ring;
  int64_t skb;
  int64_t rx_desc;
  int64_t rx_ring__q_vector__wx;
  int64_t rx_ring__last_rx_timestamp;
  int64_t rx_ring__queue_index;
  int64_t skb__protocol;
  int64_t rx_ring__netdev;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_wx_process_skb_fields;
St_wx_process_skb_fields wx_process_skb_fields(St_wx_process_skb_fields s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_rx_ring__flags, int64_t in_rx_ring, int64_t in_skb, int64_t in_rx_desc, int64_t in_rx_ring__q_vector__wx, int64_t in_rx_ring__last_rx_timestamp, int64_t in_rx_ring__queue_index, int64_t in_skb__protocol, int64_t in_rx_ring__netdev, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (in_ext_ret_0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if ((in_ext_ret_1) &&
	    (in_ext_ret_2)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.rx_ring__last_rx_timestamp ^= (((jiffies)) ^ in_rx_ring__last_rx_timestamp); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.skb__protocol ^= (((in_ext_ret_3)) ^ in_skb__protocol); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); 
  return s;
}
