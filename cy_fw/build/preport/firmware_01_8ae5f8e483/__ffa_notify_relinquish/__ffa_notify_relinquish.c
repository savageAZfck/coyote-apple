#include <stdint.h>
#define EINVAL 0
#define EOPNOTSUPP 0
#define FFA_MAX_NOTIFICATIONS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t drv_info__notify_lock;
  int64_t dev;
  int64_t dev__vm_id;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St___ffa_notify_relinquish;
St___ffa_notify_relinquish __ffa_notify_relinquish(St___ffa_notify_relinquish s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_drv_info__notify_lock, int64_t in_dev, int64_t in_dev__vm_id, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t notify_id, int64_t is_framework) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_rc_v0_0 = 0;  if (in_ext_ret_0) { s.ret ^= (((-EOPNOTSUPP)) ^ in_ret); } else { if (notify_id >= FFA_MAX_NOTIFICATIONS) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_rc_v1_1 = (in_ext_ret_1);  if (lv_rc_v1_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((lv_rc_v1_1)) ^ in_ret); } else { if (!is_framework) {int64_t lv_rc_v2_2 = (in_ext_ret_2);   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((lv_rc_v2_2)) ^ in_ret); } } }
  return s;
}
