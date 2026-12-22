#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__lock;
  int64_t dev__runtime_suspended;
  int64_t dev;
  int64_t dev__bulk_clks;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_sdhci_msm_runtime_suspend;
St_sdhci_msm_runtime_suspend sdhci_msm_runtime_suspend(St_sdhci_msm_runtime_suspend s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__lock, int64_t in_dev__runtime_suspended, int64_t in_dev, int64_t in_dev__bulk_clks, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ;int64_t lv_flags_v0_0 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.dev__runtime_suspended ^= (((1)) ^ in_dev__runtime_suspended); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((in_ext_ret_1)) ^ in_ret);
  return s;
}
