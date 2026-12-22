#include <stdint.h>
#define AIROHA_NUM_QOS_CHANNELS 0
#define AIROHA_NUM_QOS_QUEUES 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t netdev;
  int64_t skb;
  int64_t netdev__id;
  int64_t skb__priority;
  int64_t netdev__num_tx_queues;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_airoha_dev_select_queue;
St_airoha_dev_select_queue airoha_dev_select_queue(St_airoha_dev_select_queue s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_netdev, int64_t in_skb, int64_t in_netdev__id, int64_t in_skb__priority, int64_t in_netdev__num_tx_queues, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_queue_v0_0 = 0; int64_t lv_channel_v0_1 = 0; int64_t lv_channel_v1_2 = (in_ext_ret_0 ? in_ext_ret_1 : in_netdev__id); int64_t lv_channel_v2_3 = (lv_channel_v1_2 % AIROHA_NUM_QOS_CHANNELS); int64_t lv_queue_v1_4 = (in_skb__priority % AIROHA_NUM_QOS_QUEUES); int64_t lv_queue_v2_5 = (lv_channel_v2_3 * AIROHA_NUM_QOS_QUEUES + lv_queue_v1_4);  s.ret ^= (((lv_queue_v2_5 < in_netdev__num_tx_queues ? lv_queue_v2_5 : 0)) ^ in_ret);
  return s;
}
