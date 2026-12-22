#include <stdint.h>
#define AIROHA_NUM_QOS_CHANNELS 0
#define EINVAL 0
#define TC_HTB_CLASSID_ROOT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t opt__classid;
  int64_t opt__rate;
  int64_t opt__parent_classid;
  int64_t opt__extack;
  int64_t dev;
  int64_t opt__quantum;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_airoha_tc_htb_modify_queue;
St_airoha_tc_htb_modify_queue airoha_tc_htb_modify_queue(St_airoha_tc_htb_modify_queue s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_opt__classid, int64_t in_opt__rate, int64_t in_opt__parent_classid, int64_t in_opt__extack, int64_t in_dev, int64_t in_opt__quantum, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_channel_v0_0 = in_ext_ret_0 % AIROHA_NUM_QOS_CHANNELS; int64_t lv_rate_v0_1 = in_ext_ret_1 << 3; int64_t lv_err_v0_2 = 0;  if (in_opt__parent_classid != TC_HTB_CLASSID_ROOT) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EINVAL)) ^ in_ret); } else {int64_t lv_err_v1_3 = (in_ext_ret_2);  if (lv_err_v1_3) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((lv_err_v1_3)) ^ in_ret); }
  return s;
}
