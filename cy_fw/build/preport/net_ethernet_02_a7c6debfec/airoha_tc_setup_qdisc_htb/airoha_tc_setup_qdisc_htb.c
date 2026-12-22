#include <stdint.h>
#define EOPNOTSUPP 0
#define TC_HTB_CREATE 0
#define TC_HTB_DESTROY 0
#define TC_HTB_LEAF_ALLOC_QUEUE 0
#define TC_HTB_LEAF_DEL 0
#define TC_HTB_LEAF_DEL_LAST 0
#define TC_HTB_LEAF_DEL_LAST_FORCE 0
#define TC_HTB_LEAF_QUERY_QUEUE 0
#define TC_HTB_NODE_MODIFY 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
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
  int64_t ext_ret_7;
  int64_t ext_ret_8;
  int64_t ext_ret_9;
  int64_t ext_ret_10;
  int64_t ext_ret_11;
  int64_t ext_ret_12;
  int64_t ext_ret_13;
  int64_t ext_ret_14;
  int64_t ext_ret_15;
  int64_t ext_ret_16;
  int64_t ext_ret_17;
  int64_t ext_ret_18;
} St_airoha_tc_setup_qdisc_htb;
St_airoha_tc_setup_qdisc_htb airoha_tc_setup_qdisc_htb(St_airoha_tc_setup_qdisc_htb s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_opt__command, int64_t in_dev, int64_t in_opt, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5, int64_t in_ext_ret_6, int64_t in_ext_ret_7, int64_t in_ext_ret_8, int64_t in_ext_ret_9, int64_t in_ext_ret_10, int64_t in_ext_ret_11, int64_t in_ext_ret_12, int64_t in_ext_ret_13, int64_t in_ext_ret_14, int64_t in_ext_ret_15, int64_t in_ext_ret_16, int64_t in_ext_ret_17, int64_t in_ext_ret_18) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (((in_opt__command) == (TC_HTB_CREATE))) { s.ret ^= (((in_ret)) ^ in_ret);  s.ret ^= (((0)) ^ in_ret); } else { if (((in_opt__command) == (TC_HTB_DESTROY))) { s.ret ^= (((in_ext_ret_0)) ^ in_ret); } else { if (((in_opt__command) == (TC_HTB_NODE_MODIFY))) { s.ret ^= (((in_ext_ret_5)) ^ in_ret); } else { if (((in_opt__command) == (TC_HTB_LEAF_ALLOC_QUEUE))) { s.ret ^= (((in_ext_ret_9)) ^ in_ret); } else { if (((in_opt__command) == (TC_HTB_LEAF_DEL))) { s.ret ^= (((in_ext_ret_12)) ^ in_ret); } else { if (((in_opt__command) == (TC_HTB_LEAF_DEL_LAST))) { s.ret ^= (((in_ext_ret_14)) ^ in_ret); } else { if (((in_opt__command) == (TC_HTB_LEAF_DEL_LAST_FORCE))) { s.ret ^= (((in_ext_ret_16)) ^ in_ret); } else { if (((in_opt__command) == (TC_HTB_LEAF_QUERY_QUEUE))) { s.ret ^= (((in_ext_ret_18)) ^ in_ret); } else { s.ret ^= (((-EOPNOTSUPP)) ^ in_ret); } } } } } } } }
  return s;
}
