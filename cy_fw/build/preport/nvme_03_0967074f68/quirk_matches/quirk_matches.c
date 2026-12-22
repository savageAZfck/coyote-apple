#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t q__vid;
  int64_t id__vid;
  int64_t id__mn;
  int64_t q__mn;
  int64_t id__fr;
  int64_t q__fr;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_quirk_matches;
St_quirk_matches quirk_matches(St_quirk_matches s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_q__vid, int64_t in_id__vid, int64_t in_id__mn, int64_t in_q__mn, int64_t in_id__fr, int64_t in_q__fr, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.ret ^= (((in_q__vid == (in_id__vid) &&
		in_ext_ret_0 &&
		in_ext_ret_1)) ^ in_ret);
  return s;
}
