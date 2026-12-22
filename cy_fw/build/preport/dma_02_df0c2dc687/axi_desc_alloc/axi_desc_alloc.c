#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t desc__hw_desc;
  int64_t desc__nr_hw_descs;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_*axi_desc_alloc;
St_*axi_desc_alloc *axi_desc_alloc(St_*axi_desc_alloc s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_desc__hw_desc, int64_t in_desc__nr_hw_descs, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t num) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; desc = in_ext_ret_0; if (!desc) { s.ret ^= (((0)) ^ in_ret); } else { s.desc__hw_desc ^= (((in_ext_ret_1)) ^ in_desc__hw_desc); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!in_desc__hw_desc) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.desc__nr_hw_descs ^= (((num)) ^ in_desc__nr_hw_descs); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((desc)) ^ in_ret); } }
  return s;
}
