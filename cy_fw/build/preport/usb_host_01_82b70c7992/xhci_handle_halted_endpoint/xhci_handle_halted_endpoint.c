#include <stdint.h>
#define ENODEV 0
#define EP_HALTED 0
#define EP_HARD_CLEAR_TOGGLE 0
#define EP_HARD_RESET 0
#define TD_HALTED 0
#define VDEV_PORT_ERROR 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ep__vdev__slot_id;
  int64_t ep__vdev__flags;
  int64_t ep__ep_state;
  int64_t td;
  int64_t td__cancelled_td_list;
  int64_t ep__cancelled_td_list;
  int64_t td__cancel_status;
  int64_t xhci;
  int64_t ep__ep_index;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_xhci_handle_halted_endpoint;
St_xhci_handle_halted_endpoint xhci_handle_halted_endpoint(St_xhci_handle_halted_endpoint s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ep__vdev__slot_id, int64_t in_ep__vdev__flags, int64_t in_ep__ep_state, int64_t in_td, int64_t in_td__cancelled_td_list, int64_t in_ep__cancelled_td_list, int64_t in_td__cancel_status, int64_t in_xhci, int64_t in_ep__ep_index, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t reset_type) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_slot_id_v0_0 = in_ep__vdev__slot_id; int64_t lv_err_v0_1 = 0;  if (in_ep__vdev__flags & VDEV_PORT_ERROR) { s.ret ^= (((-ENODEV)) ^ in_ret); } else { if (reset_type == EP_HARD_RESET) { s.ep__ep_state ^= ((((in_ep__ep_state) | (EP_HARD_CLEAR_TOGGLE))) ^ in_ep__ep_state); if (in_td && in_ext_ret_0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.td__cancel_status ^= (((TD_HALTED)) ^ in_td__cancel_status); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_ep__ep_state & EP_HALTED) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_err_v1_2 = (in_ext_ret_1);  if (lv_err_v1_2) { s.ret ^= (((lv_err_v1_2)) ^ in_ret); } else { s.ep__ep_state ^= ((((in_ep__ep_state) | (EP_HALTED))) ^ in_ep__ep_state); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } } }
  return s;
}
