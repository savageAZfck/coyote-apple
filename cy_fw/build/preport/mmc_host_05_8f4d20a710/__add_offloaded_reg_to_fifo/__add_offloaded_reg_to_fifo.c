#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t vub300__fn;
  int64_t register_access;
  int64_t vub300__total_offload_count;
} St___add_offloaded_reg_to_fifo;
St___add_offloaded_reg_to_fifo __add_offloaded_reg_to_fifo(St___add_offloaded_reg_to_fifo s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_vub300__fn, int64_t in_register_access, int64_t in_vub300__total_offload_count, int64_t func) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t r = in_vub300__fn[func].offload_point + in_vub300__fn[func].offload_count; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); in_vub300__fn[func].offload_count += 1; s.vub300__total_offload_count ^= ((((in_vub300__total_offload_count) + (1))) ^ in_vub300__total_offload_count); 
  return s;
}
