#include <stdint.h>
#define AIROHA_GDM2_IDX 0
#define AIROHA_GDM3_IDX 0
#define AIROHA_GDM4_IDX 0
#define AIROHA_PRIV_F_WAN 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t netdev__id;
  int64_t netdev__eth;
  int64_t netdev__flags;
  int64_t netdev;
  int64_t netdev__dev_addr;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_airoha_dev_init;
St_airoha_dev_init airoha_dev_init(St_airoha_dev_init s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_netdev__id, int64_t in_netdev__eth, int64_t in_netdev__flags, int64_t in_netdev, int64_t in_netdev__dev_addr, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; if (((in_netdev__id) == (AIROHA_GDM3_IDX))) { if (in_ext_ret_0) { fallthrough;  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { if (((in_netdev__id) == (AIROHA_GDM4_IDX))) { if (in_ext_ret_1) { fallthrough;  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { if (((in_netdev__id) == (AIROHA_GDM2_IDX))) { s.netdev__flags ^= ((((in_netdev__flags) | (AIROHA_PRIV_F_WAN))) ^ in_netdev__flags);  } else { s.ret ^= (((in_ret)) ^ in_ret);  } } } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (!in_ext_ret_2 &&
	    (in_netdev__id == AIROHA_GDM3_IDX || in_netdev__id == AIROHA_GDM4_IDX)) {int64_t lv_err_v0_0 = 0; int64_t lv_err_v1_1 = (in_ext_ret_3);  if (lv_err_v1_1) { s.ret ^= (((lv_err_v1_1)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } else { s.ret ^= (((0)) ^ in_ret); }
  return s;
}
