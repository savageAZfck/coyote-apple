#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__bulk_clks;
  int64_t dev__restore_dll_config;
  int64_t dev__clk_rate;
  int64_t dev;
  int64_t dev__lock;
  int64_t dev__runtime_suspended;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_sdhci_msm_runtime_resume;
St_sdhci_msm_runtime_resume sdhci_msm_runtime_resume(St_sdhci_msm_runtime_resume s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__bulk_clks, int64_t in_dev__restore_dll_config, int64_t in_dev__clk_rate, int64_t in_dev, int64_t in_dev__lock, int64_t in_dev__runtime_suspended, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ;int64_t lv_flags_v0_0 = 0;  int64_t ret; ret = in_ext_ret_1; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { if (in_dev__restore_dll_config && in_dev__clk_rate) { ret = in_ext_ret_2; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); ret = in_ext_ret_3; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.dev__runtime_suspended ^= (((0)) ^ in_dev__runtime_suspended); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } } } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); ret = in_ext_ret_3; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.dev__runtime_suspended ^= (((0)) ^ in_dev__runtime_suspended); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } } }
  return s;
}
