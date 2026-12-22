#include <stdint.h>
#define EINVAL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t entry__vendor_id;
  int64_t entry__dev_id;
  int64_t entry;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
} St_nvme_parse_quirk_entry;
St_nvme_parse_quirk_entry nvme_parse_quirk_entry(St_nvme_parse_quirk_entry s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_entry__vendor_id, int64_t in_entry__dev_id, int64_t in_entry, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; field = in_ext_ret_0; if (!field || in_ext_ret_1) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { field = in_ext_ret_2; if (!field || in_ext_ret_3) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { field = in_ext_ret_4; if (!field) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.ret ^= (((in_ext_ret_5)) ^ in_ret); } } }
  return s;
}
