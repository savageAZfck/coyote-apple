#include <stdint.h>
#define XHCI_NEC_HOST 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t xhci__quirks;
  int64_t xhci;
  int64_t event__status;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_xhci_handle_cmd_nec_get_fw;
St_xhci_handle_cmd_nec_get_fw xhci_handle_cmd_nec_get_fw(St_xhci_handle_cmd_nec_get_fw s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_xhci__quirks, int64_t in_xhci, int64_t in_event__status, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (!(in_xhci__quirks & XHCI_NEC_HOST)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
