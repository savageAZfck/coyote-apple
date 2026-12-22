#include <stdint.h>
#define NVME_CTRL_LPA_CMD_EFFECTS_LOG 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl__effects;
  int64_t id__lpa;
  int64_t ctrl;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_init_effects;
St_nvme_init_effects nvme_init_effects(St_nvme_init_effects s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl__effects, int64_t in_id__lpa, int64_t in_ctrl, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t ret = 0; if (in_ctrl__effects) { s.ret ^= (((0)) ^ in_ret); } else { if (in_id__lpa & NVME_CTRL_LPA_CMD_EFFECTS_LOG) { ret = in_ext_ret_0; if (ret < 0) { s.ret ^= (((ret)) ^ in_ret); } else { if (!in_ctrl__effects) { ret = in_ext_ret_1; if (ret < 0) { s.ret ^= (((ret)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } } } else { if (!in_ctrl__effects) { ret = in_ext_ret_1; if (ret < 0) { s.ret ^= (((ret)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } } }
  return s;
}
