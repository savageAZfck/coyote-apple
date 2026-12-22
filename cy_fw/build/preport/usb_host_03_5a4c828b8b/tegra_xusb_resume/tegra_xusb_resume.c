#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__lock;
  int64_t dev__suspended;
  int64_t dev;
  int64_t dev__padctl_irq;
  int64_t dev__num_wakes;
  int64_t dev__wake_irqs;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_tegra_xusb_resume;
St_tegra_xusb_resume tegra_xusb_resume(St_tegra_xusb_resume s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__lock, int64_t in_dev__suspended, int64_t in_dev, int64_t in_dev__padctl_irq, int64_t in_dev__num_wakes, int64_t in_dev__wake_irqs, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_err_v0_0 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (!in_dev__suspended) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_err_v1_1 = (in_ext_ret_0);  if (lv_err_v1_1 < 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((lv_err_v1_1)) ^ in_ret); } else { if (in_ext_ret_1) {int64_t lv_i_v0_2 = 0;  if (in_ext_ret_2) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } for(lv_i_v0_2 = 0; lv_i_v0_2 < in_dev__num_wakes; lv_i_v0_2++)
			s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); } else { s.ret ^= (((in_ret)) ^ in_ret); } s.dev__suspended ^= (((0)) ^ in_dev__suspended); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
