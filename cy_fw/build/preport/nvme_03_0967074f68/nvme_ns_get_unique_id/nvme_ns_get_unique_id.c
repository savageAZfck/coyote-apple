#include <stdint.h>
#define BLK_UID_EUI64 0
#define EINVAL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ns__head__ids__nguid;
  int64_t id;
  int64_t ns__head__ids__eui64;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_ns_get_unique_id;
St_nvme_ns_get_unique_id nvme_ns_get_unique_id(St_nvme_ns_get_unique_id s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ns__head__ids__nguid, int64_t in_id, int64_t in_ns__head__ids__eui64, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t type) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (type != BLK_UID_EUI64) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { if (in_ext_ret_0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((sizeof(in_ns__head__ids__nguid))) ^ in_ret); } else { if (in_ext_ret_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((sizeof(in_ns__head__ids__eui64))) ^ in_ret); } else { s.ret ^= (((-EINVAL)) ^ in_ret); } } }
  return s;
}
