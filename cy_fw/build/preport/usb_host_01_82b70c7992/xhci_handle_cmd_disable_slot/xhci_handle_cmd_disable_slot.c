#include <stdint.h>
#define COMP_SUCCESS 0
#define XHCI_EP_LIMIT_QUIRK 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t xhci__devs;
  int64_t xhci;
  int64_t virt_dev__out_ctx;
  int64_t xhci__quirks;
  int64_t xhci__dcbaa__dev_context_ptrs;
  int64_t ext_ret_0;
} St_xhci_handle_cmd_disable_slot;
St_xhci_handle_cmd_disable_slot xhci_handle_cmd_disable_slot(St_xhci_handle_cmd_disable_slot s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_xhci__devs, int64_t in_xhci, int64_t in_virt_dev__out_ctx, int64_t in_xhci__quirks, int64_t in_xhci__dcbaa__dev_context_ptrs, int64_t in_ext_ret_0, int64_t slot_id, int64_t cmd_comp_code) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; virt_dev = in_xhci__devs[slot_id]; if (!virt_dev) { s.ret ^= (((0)) ^ in_ret); } else { slot_ctx = in_ext_ret_0; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_xhci__quirks & XHCI_EP_LIMIT_QUIRK) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (cmd_comp_code == COMP_SUCCESS) { in_xhci__dcbaa__dev_context_ptrs[slot_id] = 0; in_xhci__devs[slot_id] = 0;  } else { s.ret ^= (((in_ret)) ^ in_ret); } }
  return s;
}
