#include <stdint.h>
#define AIROHA_NUM_TX_RING 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t netdev;
  int64_t netdev__qos_channel_map;
  int64_t netdev__qos_sq_bmap;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_airoha_tc_remove_htb_queue;
St_airoha_tc_remove_htb_queue airoha_tc_remove_htb_queue(St_airoha_tc_remove_htb_queue s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_netdev, int64_t in_netdev__qos_channel_map, int64_t in_netdev__qos_sq_bmap, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t queue) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_num_tx_queues_v0_0 = AIROHA_NUM_TX_RING;  ; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (!in_ext_ret_0) {int64_t lv_num_tx_queues_v1_1 = ((lv_num_tx_queues_v0_0) + (in_ext_ret_1 + 1));   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
