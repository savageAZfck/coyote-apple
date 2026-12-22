#include <stdint.h>
#define NVME_CTRL_ATTR_ELBAS 0
#define NVME_ENABLE_ACRE 0
#define NVME_ENABLE_LBAFEE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl__crdt;
  int64_t ctrl__ctratt;
  int64_t host__acre;
  int64_t host__lbafee;
  int64_t ctrl;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_configure_host_options;
St_nvme_configure_host_options nvme_configure_host_options(St_nvme_configure_host_options s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl__crdt, int64_t in_ctrl__ctratt, int64_t in_host__acre, int64_t in_host__lbafee, int64_t in_ctrl, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_acre_v0_0 = 0; int64_t lv_lbafee_v0_1 = 0;  int64_t ret; if (in_ctrl__crdt[0]) {int64_t lv_acre_v1_2 = (NVME_ENABLE_ACRE);   } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_ctrl__ctratt & NVME_CTRL_ATTR_ELBAS) {int64_t lv_lbafee_v1_3 = (NVME_ENABLE_LBAFEE);   } else { s.ret ^= (((in_ret)) ^ in_ret); } if (!lv_acre_v1_2 && !lv_lbafee_v1_3) { s.ret ^= (((0)) ^ in_ret); } else { host = in_ext_ret_0; if (!host) { s.ret ^= (((0)) ^ in_ret); } else { s.host__acre ^= (((lv_acre_v1_2)) ^ in_host__acre); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.host__lbafee ^= (((lv_lbafee_v1_3)) ^ in_host__lbafee); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); ret = in_ext_ret_1; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } }
  return s;
}
