#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dst;
  int64_t src;
  int64_t ep_mem_access__impdef_val;
  int64_t ext_ret_0;
} St_ffa_emad_impdef_value_init;
St_ffa_emad_impdef_value_init ffa_emad_impdef_value_init(St_ffa_emad_impdef_value_init s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dst, int64_t in_src, int64_t in_ep_mem_access__impdef_val, int64_t in_ext_ret_0, int64_t version) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (in_ext_ret_0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
