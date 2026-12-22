#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t cmnd;
  int64_t cmnd__common;
  int64_t ns__head__ns_id;
} St_nvme_setup_flush;
St_nvme_setup_flush nvme_setup_flush(St_nvme_setup_flush s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_cmnd, int64_t in_cmnd__common, int64_t in_ns__head__ns_id) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); in_cmnd__common.opcode = nvme_cmd_flush; in_cmnd__common.nsid = (in_ns__head__ns_id); 
  return s;
}
