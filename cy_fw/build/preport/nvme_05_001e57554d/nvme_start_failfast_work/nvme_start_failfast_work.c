#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl__opts;
  int64_t ctrl__opts__fast_io_fail_tmo;
  int64_t ctrl__failfast_work;
} St_nvme_start_failfast_work;
St_nvme_start_failfast_work nvme_start_failfast_work(St_nvme_start_failfast_work s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl__opts, int64_t in_ctrl__opts__fast_io_fail_tmo, int64_t in_ctrl__failfast_work) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (!in_ctrl__opts || in_ctrl__opts__fast_io_fail_tmo == -1) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
