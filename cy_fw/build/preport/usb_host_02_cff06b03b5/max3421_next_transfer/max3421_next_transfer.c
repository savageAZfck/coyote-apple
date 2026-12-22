#include <stdint.h>
#define EINVAL 0
#define MAX3421_HI_HXFRDN_BIT 0
#define MAX3421_HXFR_HS_IN 0
#define MAX3421_HXFR_HS_OUT 0
#define PKT_STATE_SETUP 0
#define PKT_STATE_TERMINATE 0
#define PKT_STATE_TRANSFER 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t hcd;
  int64_t hcd__ep__hcpriv;
  int64_t max3421_ep__pkt_state;
  int64_t hcd__hien;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
} St_max3421_next_transfer;
St_max3421_next_transfer max3421_next_transfer(St_max3421_next_transfer s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_hcd, int64_t in_hcd__ep__hcpriv, int64_t in_max3421_ep__pkt_state, int64_t in_hcd__hien, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t fast_retransmit) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ;int64_t lv_cmd_v0_0 = -EINVAL;  if (!in_hcd) { s.ret ^= (((0)) ^ in_ret); } else { max3421_ep = in_hcd__ep__hcpriv; if (((in_max3421_ep__pkt_state) == (PKT_STATE_SETUP))) {int64_t lv_cmd_v1_1 = (in_ext_ret_0);   } else { if (((in_max3421_ep__pkt_state) == (PKT_STATE_TRANSFER))) { if (in_ext_ret_1) {int64_t lv_cmd_v2_2 = (in_ext_ret_2);   } else {int64_t lv_cmd_v3_3 = (in_ext_ret_3);   } } else { if (((in_max3421_ep__pkt_state) == (PKT_STATE_TERMINATE))) { if (in_ext_ret_4) {int64_t lv_cmd_v4_4 = (MAX3421_HXFR_HS_OUT);   } else {int64_t lv_cmd_v5_5 = (MAX3421_HXFR_HS_IN);   } } else { s.ret ^= (((in_ret)) ^ in_ret); } } } if (lv_cmd_v5_5 < 0) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.hcd__hien ^= ((((in_hcd__hien) | ((1 << (MAX3421_HI_HXFRDN_BIT))))) ^ in_hcd__hien);  } }
  return s;
}
