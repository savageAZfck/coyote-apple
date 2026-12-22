#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ehci;
  int64_t ehci__regs__frame_index;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_ehci_brcm_wait_for_sof;
St_ehci_brcm_wait_for_sof ehci_brcm_wait_for_sof(St_ehci_brcm_wait_for_sof s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ehci, int64_t in_ehci__regs__frame_index, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t delay) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_frame_idx_v0_0 = in_ext_ret_0; int64_t lv_val_v0_1 = 0; int64_t lv_res_v0_2 = 0; int64_t lv_res_v1_3 = (in_ext_ret_1);  if (lv_res_v1_3) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
