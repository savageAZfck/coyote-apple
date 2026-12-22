#include <stdint.h>
#define NVME_CTRL_OACS_SEC_SUPP 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl__oacs;
  int64_t ctrl__opal_dev;
  int64_t ctrl;
  int64_t ext_ret_0;
} St_nvme_configure_opal;
St_nvme_configure_opal nvme_configure_opal(St_nvme_configure_opal s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl__oacs, int64_t in_ctrl__opal_dev, int64_t in_ctrl, int64_t in_ext_ret_0, int64_t was_suspended) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (in_ctrl__oacs & NVME_CTRL_OACS_SEC_SUPP) { if (!in_ctrl__opal_dev) { s.ctrl__opal_dev ^= (((in_ext_ret_0)) ^ in_ctrl__opal_dev);  } else { if (was_suspended) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ctrl__opal_dev ^= (((0)) ^ in_ctrl__opal_dev); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  }
  return s;
}
