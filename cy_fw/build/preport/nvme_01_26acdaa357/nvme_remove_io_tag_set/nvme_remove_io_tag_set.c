#include <stdint.h>
#define NVME_F_FABRICS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl__ops__flags;
  int64_t ctrl__connect_q;
  int64_t ctrl__tagset;
} St_nvme_remove_io_tag_set;
St_nvme_remove_io_tag_set nvme_remove_io_tag_set(St_nvme_remove_io_tag_set s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl__ops__flags, int64_t in_ctrl__connect_q, int64_t in_ctrl__tagset) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (in_ctrl__ops__flags & NVME_F_FABRICS) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
