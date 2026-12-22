#include <stdint.h>
#define ESHUTDOWN 0
#define XHCI_STATE_DYING 0
#define XHCI_STATE_HALTED 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t xhci__cmd_ring_reserved_trbs;
  int64_t xhci__xhc_state;
  int64_t xhci;
  int64_t xhci__cmd_ring;
  int64_t cmd__command_trb;
  int64_t xhci__cmd_ring__enqueue;
  int64_t xhci__cmd_list;
  int64_t xhci__current_cmd;
  int64_t cmd;
  int64_t cmd__cmd_list;
  int64_t xhci__cmd_ring__cycle_state;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_queue_command;
St_queue_command queue_command(St_queue_command s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_xhci__cmd_ring_reserved_trbs, int64_t in_xhci__xhc_state, int64_t in_xhci, int64_t in_xhci__cmd_ring, int64_t in_cmd__command_trb, int64_t in_xhci__cmd_ring__enqueue, int64_t in_xhci__cmd_list, int64_t in_xhci__current_cmd, int64_t in_cmd, int64_t in_cmd__cmd_list, int64_t in_xhci__cmd_ring__cycle_state, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t field1, int64_t field2, int64_t field3, int64_t field4, int64_t command_must_succeed) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_reserved_trbs_v0_0 = in_xhci__cmd_ring_reserved_trbs;  int64_t ret; if ((in_xhci__xhc_state & XHCI_STATE_DYING) ||
		(in_xhci__xhc_state & XHCI_STATE_HALTED)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-ESHUTDOWN)) ^ in_ret); } else { if (!command_must_succeed) { lv_reserved_trbs_v0_0++;  } else { s.ret ^= (((in_ret)) ^ in_ret); } ret = in_ext_ret_0; if (ret < 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (command_must_succeed) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((ret)) ^ in_ret); } else { s.cmd__command_trb ^= (((in_xhci__cmd_ring__enqueue)) ^ in_cmd__command_trb); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_ext_ret_1) { s.xhci__current_cmd ^= (((in_cmd)) ^ in_xhci__current_cmd); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
