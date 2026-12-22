#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t cmd__cmd_list;
  int64_t cmd__completion;
  int64_t cmd__status;
  int64_t cmd__comp_param;
  int64_t cmd;
} St_xhci_complete_del_and_free_cmd;
St_xhci_complete_del_and_free_cmd xhci_complete_del_and_free_cmd(St_xhci_complete_del_and_free_cmd s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_cmd__cmd_list, int64_t in_cmd__completion, int64_t in_cmd__status, int64_t in_cmd__comp_param, int64_t in_cmd, int64_t comp_code, int64_t comp_param) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_cmd__completion) { s.cmd__status ^= (((comp_code)) ^ in_cmd__status); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.cmd__comp_param ^= (((comp_param)) ^ in_cmd__comp_param); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
