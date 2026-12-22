#include <stdint.h>
#define NVME_CMD_EFFECTS_CSE_MASK 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl;
  int64_t ns;
  int64_t ctrl__scan_lock;
  int64_t ctrl__subsys__lock;
  int64_t ctrl__subsys;
  int64_t ext_ret_0;
} St_nvme_passthru_start;
St_nvme_passthru_start nvme_passthru_start(St_nvme_passthru_start s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl, int64_t in_ns, int64_t in_ctrl__scan_lock, int64_t in_ctrl__subsys__lock, int64_t in_ctrl__subsys, int64_t in_ext_ret_0, int64_t opcode) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_effects_v0_0 = in_ext_ret_0;  if (lv_effects_v0_0 & NVME_CMD_EFFECTS_CSE_MASK) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((lv_effects_v0_0)) ^ in_ret);
  return s;
}
