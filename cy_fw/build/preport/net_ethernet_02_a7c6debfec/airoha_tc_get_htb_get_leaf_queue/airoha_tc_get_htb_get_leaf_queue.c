#include <stdint.h>
#define AIROHA_NUM_QOS_CHANNELS 0
#define AIROHA_NUM_TX_RING 0
#define EINVAL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t opt__classid;
  int64_t netdev__qos_sq_bmap;
  int64_t opt__extack;
  int64_t opt__qid;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_airoha_tc_get_htb_get_leaf_queue;
St_airoha_tc_get_htb_get_leaf_queue airoha_tc_get_htb_get_leaf_queue(St_airoha_tc_get_htb_get_leaf_queue s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_opt__classid, int64_t in_netdev__qos_sq_bmap, int64_t in_opt__extack, int64_t in_opt__qid, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_channel_v0_0 = in_ext_ret_0 % AIROHA_NUM_QOS_CHANNELS;  ; if (!in_ext_ret_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.opt__qid ^= (((AIROHA_NUM_TX_RING + lv_channel_v0_0)) ^ in_opt__qid); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); }
  return s;
}
