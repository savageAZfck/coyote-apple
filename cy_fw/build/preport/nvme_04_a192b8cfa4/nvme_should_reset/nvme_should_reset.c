#include <stdint.h>
#define NVME_CSTS_CFS 0
#define NVME_CSTS_NSSRO 0
#define NVME_CTRL_CONNECTING 0
#define NVME_CTRL_RESETTING 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__subsystem;
  int64_t dev__ctrl;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_should_reset;
St_nvme_should_reset nvme_should_reset(St_nvme_should_reset s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__subsystem, int64_t in_dev__ctrl, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t csts) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_nssro_v0_0 = in_dev__subsystem && (csts & NVME_CSTS_NSSRO);  if (((in_ext_ret_0) == (NVME_CTRL_RESETTING))) { s.ret ^= (((0)) ^ in_ret); } else { if (((in_ext_ret_1) == (NVME_CTRL_CONNECTING))) { s.ret ^= (((0)) ^ in_ret); } else { s.ret ^= (((in_ret)) ^ in_ret);  if (!(csts & NVME_CSTS_CFS) && !lv_nssro_v0_0) { s.ret ^= (((0)) ^ in_ret); } else { s.ret ^= (((1)) ^ in_ret); } } }
  return s;
}
