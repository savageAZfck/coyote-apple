#include <stdint.h>
#define EINVAL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__vm_id;
  int64_t cb;
  int64_t cb_info;
  int64_t dev__uuid;
  int64_t drv_info__notifier_hash;
  int64_t cb__hnode;
  int64_t cb_info__hnode;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_update_notifier_cb;
St_update_notifier_cb update_notifier_cb(St_update_notifier_cb s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__vm_id, int64_t in_cb, int64_t in_cb_info, int64_t in_dev__uuid, int64_t in_drv_info__notifier_hash, int64_t in_cb__hnode, int64_t in_cb_info__hnode, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t notify_id, int64_t is_framework) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; enum notify_type type = in_ext_ret_0;int64_t lv_cb_found_v0_0 = 0; int64_t lv_is_registration_v0_1 = !!in_cb;  if (is_framework) { s.cb_info ^= (((in_ext_ret_1)) ^ in_cb_info);  } else { s.cb_info ^= (((in_ext_ret_2)) ^ in_cb_info);  }int64_t lv_cb_found_v1_2 = (!!in_cb_info);  if (!(lv_is_registration_v0_1 ^ lv_cb_found_v1_2)) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { if (lv_is_registration_v0_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } s.ret ^= (((0)) ^ in_ret); }
  return s;
}
