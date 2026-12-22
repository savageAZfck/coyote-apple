#include <stdint.h>
#define XHCI_MTK_HOST 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t xhci__hci_version;
  int64_t xhci__quirks;
  int64_t urb__dev;
  int64_t urb__ep;
  int64_t ext_ret_0;
} St_xhci_td_remainder;
St_xhci_td_remainder xhci_td_remainder(St_xhci_td_remainder s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_xhci__hci_version, int64_t in_xhci__quirks, int64_t in_urb__dev, int64_t in_urb__ep, int64_t in_ext_ret_0, int64_t transferred, int64_t trb_buff_len, int64_t td_total_len, int64_t more_trbs_coming) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_maxp_v0_0 = 0; int64_t lv_total_packet_count_v0_1 = 0;  if (in_xhci__hci_version < 0x100 && !(in_xhci__quirks & XHCI_MTK_HOST)) { s.ret ^= (((((td_total_len - transferred) >> 10))) ^ in_ret); } else { if (!more_trbs_coming || (transferred == 0 && trb_buff_len == 0) ||
	    trb_buff_len == td_total_len) { s.ret ^= (((0)) ^ in_ret); } else { if ((in_xhci__quirks & XHCI_MTK_HOST) && (in_xhci__hci_version < 0x100)) { trb_buff_len = 0;  } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_maxp_v1_2 = (in_ext_ret_0); int64_t lv_total_packet_count_v1_3 = ((lv_maxp_v1_2));  s.ret ^= ((((lv_total_packet_count_v1_3 - ((transferred + trb_buff_len) / lv_maxp_v1_2)))) ^ in_ret); } }
  return s;
}
