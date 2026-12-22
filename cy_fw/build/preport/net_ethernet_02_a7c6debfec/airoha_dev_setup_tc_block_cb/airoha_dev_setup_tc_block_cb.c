#include <stdint.h>
#define EOPNOTSUPP 0
#define TC_SETUP_CLSFLOWER 0
#define TC_SETUP_CLSMATCHALL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t cb_priv;
  int64_t cb_priv__ppe__dev;
  int64_t type_data;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_airoha_dev_setup_tc_block_cb;
St_airoha_dev_setup_tc_block_cb airoha_dev_setup_tc_block_cb(St_airoha_dev_setup_tc_block_cb s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_cb_priv, int64_t in_cb_priv__ppe__dev, int64_t in_type_data, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t type) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ; if (!in_ext_ret_0) { s.ret ^= (((-EOPNOTSUPP)) ^ in_ret); } else { if (((type) == (TC_SETUP_CLSFLOWER))) { s.ret ^= (((in_ext_ret_1)) ^ in_ret); } else { if (((type) == (TC_SETUP_CLSMATCHALL))) { s.ret ^= (((in_ext_ret_3)) ^ in_ret); } else { s.ret ^= (((-EOPNOTSUPP)) ^ in_ret); } } }
  return s;
}
