#include <stdint.h>
#define XHCI_STATE_DYING 0
#define XHCI_STATE_REMOVING 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t xhci__xhc_state;
  int64_t xhci;
  int64_t xhci__max_slots;
  int64_t xhci__devs;
  int64_t ext_ret_0;
} St_xhci_hc_died;
St_xhci_hc_died xhci_hc_died(St_xhci_hc_died s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_xhci__xhc_state, int64_t in_xhci, int64_t in_xhci__max_slots, int64_t in_xhci__devs, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_notify_v0_0 = 0; int64_t lv_i_v0_1 = 0; int64_t lv_j_v0_2 = 0;  if (in_xhci__xhc_state & XHCI_STATE_DYING) { s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_notify_v1_3 = (!(in_xhci__xhc_state & XHCI_STATE_REMOVING));  if (lv_notify_v1_3) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.xhci__xhc_state ^= ((((in_xhci__xhc_state) | (XHCI_STATE_DYING))) ^ in_xhci__xhc_state); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); for(lv_i_v0_1 = 0; lv_i_v0_1 <= in_xhci__max_slots; lv_i_v0_1++) {
		if(!in_xhci__devs[lv_i_v0_1])
			continue;
		for(lv_j_v0_2 = 0; lv_j_v0_2 < 31; lv_j_v0_2++)
			s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
	} if (lv_notify_v1_3) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } }
  return s;
}
