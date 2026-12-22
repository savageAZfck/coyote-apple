#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t hcd__big_endian_mmio;
  int64_t hcd__caps;
  int64_t hcd__regs;
  int64_t hcd;
  int64_t hcd__caps__hc_capbase;
  int64_t hcd__regs__command;
  int64_t hcd__regs__brcm_insnreg;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_ehci_brcm_reset;
St_ehci_brcm_reset ehci_brcm_reset(St_ehci_brcm_reset s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_hcd__big_endian_mmio, int64_t in_hcd__caps, int64_t in_hcd__regs, int64_t in_hcd, int64_t in_hcd__caps__hc_capbase, int64_t in_hcd__regs__command, int64_t in_hcd__regs__brcm_insnreg, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_len_v0_0 = 0;  s.hcd__big_endian_mmio ^= (((1)) ^ in_hcd__big_endian_mmio); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.hcd__caps ^= ((((void  *)in_hcd__regs)) ^ in_hcd__caps); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);int64_t lv_len_v1_1 = (in_ext_ret_1);  s.hcd__regs ^= ((((void  *)(in_hcd__regs + lv_len_v1_1))) ^ in_hcd__regs); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((in_ext_ret_2)) ^ in_ret);
  return s;
}
