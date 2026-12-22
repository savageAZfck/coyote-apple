#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__config_lock;
  int64_t dev__config_driver_disabled;
  int64_t dev__config_change_pending;
  int64_t dev;
} St_virtio_config_driver_enable;
St_virtio_config_driver_enable virtio_config_driver_enable(St_virtio_config_driver_enable s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__config_lock, int64_t in_dev__config_driver_disabled, int64_t in_dev__config_change_pending, int64_t in_dev) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.dev__config_driver_disabled ^= (((0)) ^ in_dev__config_driver_disabled); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_dev__config_change_pending) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
