#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__clk;
  int64_t dev;
  int64_t dev__regs__brcm_insnreg;
  int64_t ext_ret_0;
} St_ehci_brcm_resume;
St_ehci_brcm_resume ehci_brcm_resume(St_ehci_brcm_resume s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__clk, int64_t in_dev, int64_t in_dev__regs__brcm_insnreg, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ;int64_t lv_err_v0_0 = 0; int64_t lv_err_v1_1 = (in_ext_ret_0);  if (lv_err_v1_1) { s.ret ^= (((lv_err_v1_1)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); }
  return s;
}
