#include <stdint.h>
#define XHCI_MSG_MAX 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t s__udev__bus;
  int64_t s__out_ctx;
  int64_t s__out_ctx__dma;
  int64_t slot_ctx__dev_info;
  int64_t slot_ctx__dev_info2;
  int64_t slot_ctx__tt_info;
  int64_t slot_ctx__dev_state;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_xhci_slot_context_show;
St_xhci_slot_context_show xhci_slot_context_show(St_xhci_slot_context_show s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_s__udev__bus, int64_t in_s__out_ctx, int64_t in_s__out_ctx__dma, int64_t in_slot_ctx__dev_info, int64_t in_slot_ctx__dev_info2, int64_t in_slot_ctx__tt_info, int64_t in_slot_ctx__dev_state, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ; ; int64_t			str[XHCI_MSG_MAX]; xhci = in_ext_ret_1; slot_ctx = in_ext_ret_2; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);
  return s;
}
