#include <stdint.h>
#define DEBUG 0
#define MAX3421_HI_HXFRDN_BIT 0
#define MAX3421_HI_RCVDAV_BIT 0
#define MAX3421_HRSL_OK 0
#define MAX3421_HRSL_RESULT_MASK 0
#define PIPE_CONTROL 0
#define PKT_STATE_SETUP 0
#define PKT_STATE_TERMINATE 0
#define PKT_STATE_TRANSFER 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t hcd__hien;
  int64_t hcd;
  int64_t hcd__err_stat;
  int64_t hcd__ep__hcpriv;
  int64_t max3421_ep__naks;
  int64_t max3421_ep__retries;
  int64_t max3421_ep__pkt_state;
  int64_t hcd__transfer_buffer_length;
  int64_t hcd__pipe;
  int64_t hcd__urb_done;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
} St_max3421_host_transfer_done;
St_max3421_host_transfer_done max3421_host_transfer_done(St_max3421_host_transfer_done s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_hcd__hien, int64_t in_hcd, int64_t in_hcd__err_stat, int64_t in_hcd__ep__hcpriv, int64_t in_max3421_ep__naks, int64_t in_max3421_ep__retries, int64_t in_max3421_ep__pkt_state, int64_t in_hcd__transfer_buffer_length, int64_t in_hcd__pipe, int64_t in_hcd__urb_done, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ;int64_t lv_result_code_v0_0 = 0; int64_t lv_hrsl_v0_1 = 0; int64_t lv_urb_done_v0_2 = 0;  s.hcd__hien ^= ((((in_hcd__hien) & (~((1 << (MAX3421_HI_HXFRDN_BIT)) |
			       (1 << (MAX3421_HI_RCVDAV_BIT)))))) ^ in_hcd__hien);int64_t lv_hrsl_v1_3 = (in_ext_ret_0); int64_t lv_result_code_v1_4 = (lv_hrsl_v1_3 & MAX3421_HRSL_RESULT_MASK);  #ifdef DEBUG
	++in_hcd__err_stat[lv_result_code_v1_4]; #endif

	max3421_ep = in_hcd__ep__hcpriv; if ((lv_result_code_v1_4 != MAX3421_HRSL_OK)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.max3421_ep__naks ^= (((0)) ^ in_max3421_ep__naks); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.max3421_ep__retries ^= (((0)) ^ in_max3421_ep__retries); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (((in_max3421_ep__pkt_state) == (PKT_STATE_SETUP))) { if (in_hcd__transfer_buffer_length > 0) { s.max3421_ep__pkt_state ^= (((PKT_STATE_TRANSFER)) ^ in_max3421_ep__pkt_state);  } else { s.max3421_ep__pkt_state ^= (((PKT_STATE_TERMINATE)) ^ in_max3421_ep__pkt_state);  } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { if (((in_max3421_ep__pkt_state) == (PKT_STATE_TRANSFER))) { if (in_ext_ret_1) {int64_t lv_urb_done_v1_5 = (in_ext_ret_2);   } else {int64_t lv_urb_done_v2_6 = (in_ext_ret_3);   } if (lv_urb_done_v2_6 > 0 && in_ext_ret_4 == PIPE_CONTROL) { s.hcd__urb_done ^= (((lv_urb_done_v2_6 = 0)) ^ in_hcd__urb_done); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.max3421_ep__pkt_state ^= (((PKT_STATE_TERMINATE)) ^ in_max3421_ep__pkt_state); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { if (((in_max3421_ep__pkt_state) == (PKT_STATE_TERMINATE))) {int64_t lv_urb_done_v3_7 = (1);   } else { s.ret ^= (((in_ret)) ^ in_ret); } } } if (lv_urb_done_v3_7) { s.hcd__urb_done ^= (((lv_urb_done_v3_7)) ^ in_hcd__urb_done);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else
		in_ext_ret_5;  }
  return s;
}
