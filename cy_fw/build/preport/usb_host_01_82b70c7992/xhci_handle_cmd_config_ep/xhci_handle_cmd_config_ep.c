#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t xhci__devs;
  int64_t virt_dev__in_ctx;
  int64_t xhci;
  int64_t ctrl_ctx__add_flags;
  int64_t virt_dev__out_ctx;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_xhci_handle_cmd_config_ep;
St_xhci_handle_cmd_config_ep xhci_handle_cmd_config_ep(St_xhci_handle_cmd_config_ep s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_xhci__devs, int64_t in_virt_dev__in_ctx, int64_t in_xhci, int64_t in_ctrl_ctx__add_flags, int64_t in_virt_dev__out_ctx, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t slot_id) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ;int64_t lv_ep_index_v0_0 = 0; int64_t lv_add_flags_v0_1 = 0;  virt_dev = in_xhci__devs[slot_id]; if (!virt_dev) { s.ret ^= (((0)) ^ in_ret); } else { ctrl_ctx = in_ext_ret_0; if (!ctrl_ctx) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_add_flags_v1_2 = ((in_ctrl_ctx__add_flags)); int64_t lv_ep_index_v1_3 = (in_ext_ret_1 - 1);  ep_ctx = in_ext_ret_2; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
