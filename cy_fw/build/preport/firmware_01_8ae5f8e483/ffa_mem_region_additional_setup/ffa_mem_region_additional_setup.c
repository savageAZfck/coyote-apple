#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t mem_region__ep_mem_size;
  int64_t mem_region__ep_mem_offset;
  int64_t mem_region;
  int64_t mem_region__reserved;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_ffa_mem_region_additional_setup;
St_ffa_mem_region_additional_setup ffa_mem_region_additional_setup(St_ffa_mem_region_additional_setup s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_mem_region__ep_mem_size, int64_t in_mem_region__ep_mem_offset, int64_t in_mem_region, int64_t in_mem_region__reserved, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t version) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (!in_ext_ret_0) { s.mem_region__ep_mem_size ^= (((0)) ^ in_mem_region__ep_mem_size); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { s.mem_region__ep_mem_size ^= (((in_ext_ret_1)) ^ in_mem_region__ep_mem_size); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.mem_region__ep_mem_offset ^= (((sizeof(*in_mem_region))) ^ in_mem_region__ep_mem_offset); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
