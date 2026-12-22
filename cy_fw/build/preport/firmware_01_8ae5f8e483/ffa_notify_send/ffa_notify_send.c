#include <stdint.h>
#define EOPNOTSUPP 0
#define PER_VCPU_NOTIFICATION_FLAG 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__vm_id;
  int64_t drv_info__vm_id;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_ffa_notify_send;
St_ffa_notify_send ffa_notify_send(St_ffa_notify_send s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__vm_id, int64_t in_drv_info__vm_id, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t notify_id, int64_t is_per_vcpu, int64_t vcpu) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_flags_v0_0 = 0;  if (in_ext_ret_0) { s.ret ^= (((-EOPNOTSUPP)) ^ in_ret); } else { if (is_per_vcpu) {int64_t lv_flags_v1_1 = ((lv_flags_v0_0) | ((PER_VCPU_NOTIFICATION_FLAG | vcpu << 16)));   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((in_ext_ret_1)) ^ in_ret); }
  return s;
}
