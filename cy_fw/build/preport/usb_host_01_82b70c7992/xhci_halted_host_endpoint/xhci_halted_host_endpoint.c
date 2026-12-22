#include <stdint.h>
#define COMP_BABBLE_DETECTED_ERROR 0
#define COMP_SPLIT_TRANSACTION_ERROR 0
#define COMP_STALL_ERROR 0
#define COMP_USB_TRANSACTION_ERROR 0
#define CTRL_EP 0
#define EP_STATE_HALTED 0
#define ISOC_IN_EP 0
#define ISOC_OUT_EP 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ep_ctx__ep_info2;
  int64_t xhci__hci_version;
  int64_t ep_ctx;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_xhci_halted_host_endpoint;
St_xhci_halted_host_endpoint xhci_halted_host_endpoint(St_xhci_halted_host_endpoint s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ep_ctx__ep_info2, int64_t in_xhci__hci_version, int64_t in_ep_ctx, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t comp_code) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_ep_type_v0_0 = in_ext_ret_0;  if (((comp_code) == (COMP_STALL_ERROR))) { s.ret ^= (((1)) ^ in_ret); } else { if (((comp_code) == (COMP_BABBLE_DETECTED_ERROR))) { if (in_xhci__hci_version <= 0x95 && lv_ep_type_v0_0 == CTRL_EP) { s.ret ^= (((in_ext_ret_2 == EP_STATE_HALTED)) ^ in_ret); } else { fallthrough; s.ret ^= (((lv_ep_type_v0_0 != ISOC_IN_EP && lv_ep_type_v0_0 != ISOC_OUT_EP)) ^ in_ret); } } else { if (((comp_code) == (COMP_USB_TRANSACTION_ERROR))) { s.ret ^= (((lv_ep_type_v0_0 != ISOC_IN_EP && lv_ep_type_v0_0 != ISOC_OUT_EP)) ^ in_ret); } else { if (((comp_code) == (COMP_SPLIT_TRANSACTION_ERROR))) { s.ret ^= (((lv_ep_type_v0_0 != ISOC_IN_EP && lv_ep_type_v0_0 != ISOC_OUT_EP)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } }
  return s;
}
