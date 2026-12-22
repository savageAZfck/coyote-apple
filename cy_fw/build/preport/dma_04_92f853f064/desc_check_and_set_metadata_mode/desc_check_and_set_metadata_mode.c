#include <stdint.h>
#define EINVAL 0
#define ENOTSUPP 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t desc__desc_metadata_mode;
  int64_t desc__chan;
  int64_t ext_ret_0;
} St_desc_check_and_set_metadata_mode;
St_desc_check_and_set_metadata_mode desc_check_and_set_metadata_mode(St_desc_check_and_set_metadata_mode s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_desc__desc_metadata_mode, int64_t in_desc__chan, int64_t in_ext_ret_0, int64_t mode) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (!in_desc__desc_metadata_mode) { if (in_ext_ret_0) { s.desc__desc_metadata_mode ^= (((mode)) ^ in_desc__desc_metadata_mode); s.ret ^= (((0)) ^ in_ret); } else { s.ret ^= (((-ENOTSUPP)) ^ in_ret); } } else { if (in_desc__desc_metadata_mode != mode) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
