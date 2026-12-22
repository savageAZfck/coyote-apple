#include <stdint.h>
#define AIROHA_NUM_QOS_CHANNELS 0
#define EINVAL 0
#define EOPNOTSUPP 0
#define TC_ETS_DESTROY 0
#define TC_ETS_REPLACE 0
#define TC_ETS_STATS 0
#define TC_H_ROOT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t opt__parent;
  int64_t opt__handle;
  int64_t opt__command;
  int64_t dev;
  int64_t opt;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
  int64_t ext_ret_6;
} St_airoha_tc_setup_qdisc_ets;
St_airoha_tc_setup_qdisc_ets airoha_tc_setup_qdisc_ets(St_airoha_tc_setup_qdisc_ets s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_opt__parent, int64_t in_opt__handle, int64_t in_opt__command, int64_t in_dev, int64_t in_opt, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5, int64_t in_ext_ret_6) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_channel_v0_0 = 0;  if (in_opt__parent == TC_H_ROOT) { s.ret ^= (((-EINVAL)) ^ in_ret); } else {int64_t lv_channel_v1_1 = (in_ext_ret_0 >> 16); int64_t lv_channel_v2_2 = (lv_channel_v1_1 % AIROHA_NUM_QOS_CHANNELS);  if (((in_opt__command) == (TC_ETS_REPLACE))) { s.ret ^= (((in_ext_ret_1)) ^ in_ret); } else { if (((in_opt__command) == (TC_ETS_DESTROY))) { s.ret ^= (((in_ext_ret_4)) ^ in_ret); } else { if (((in_opt__command) == (TC_ETS_STATS))) { s.ret ^= (((in_ext_ret_6)) ^ in_ret); } else { s.ret ^= (((-EOPNOTSUPP)) ^ in_ret); } } } }
  return s;
}
