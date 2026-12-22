#include <stdint.h>
#define FLAG_IO_FIXED_1V8 0
#define SDHCI_CTRL_VDD_180 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host;
  int64_t host__flags;
  int64_t ext_ret_0;
} St_th1520_sdhci_reset;
St_th1520_sdhci_reset th1520_sdhci_reset(St_th1520_sdhci_reset s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host, int64_t in_host__flags, int64_t in_ext_ret_0, int64_t mask) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_ctrl_2_v0_0 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_host__flags & FLAG_IO_FIXED_1V8) {int64_t lv_ctrl_2_v1_1 = (in_ext_ret_0);  if (!(lv_ctrl_2_v1_1 & SDHCI_CTRL_VDD_180)) {int64_t lv_ctrl_2_v2_2 = ((lv_ctrl_2_v1_1) | (SDHCI_CTRL_VDD_180));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
