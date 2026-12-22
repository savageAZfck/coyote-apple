#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t wx__num_rx_queues;
  int64_t wx__num_tx_queues;
  int64_t wx__queues_per_pool;
  int64_t wx;
  int64_t ext_ret_0;
} St_wx_set_num_queues;
St_wx_set_num_queues wx_set_num_queues(St_wx_set_num_queues s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_wx__num_rx_queues, int64_t in_wx__num_tx_queues, int64_t in_wx__queues_per_pool, int64_t in_wx, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.wx__num_rx_queues ^= (((1)) ^ in_wx__num_rx_queues); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.wx__num_tx_queues ^= (((1)) ^ in_wx__num_tx_queues); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.wx__queues_per_pool ^= (((1)) ^ in_wx__queues_per_pool); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_ext_ret_0) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
