#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tdc__tdma__base_addr;
  int64_t tdc__chan_base_offset;
} St_tdc_write;
St_tdc_write tdc_write(St_tdc_write s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tdc__tdma__base_addr, int64_t in_tdc__chan_base_offset, int64_t reg, int64_t val) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
