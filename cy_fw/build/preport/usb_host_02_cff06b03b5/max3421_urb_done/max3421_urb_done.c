#include <stdint.h>
#define MAX3421_HRSL_RCVTOGRD_BIT 0
#define MAX3421_HRSL_SNDTOGRD_BIT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t hcd__urb_done;
  int64_t hcd__curr_urb;
  int64_t hcd;
  int64_t urb__ep__desc;
  int64_t urb__dev;
  int64_t hcd__lock;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_max3421_urb_done;
St_max3421_urb_done max3421_urb_done(St_max3421_urb_done s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_hcd__urb_done, int64_t in_hcd__curr_urb, int64_t in_hcd, int64_t in_urb__ep__desc, int64_t in_urb__dev, int64_t in_hcd__lock, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_flags_v0_0 = 0;  ;int64_t lv_status_v0_1 = 0; int64_t lv_status_v1_2 = (in_hcd__urb_done);  s.hcd__urb_done ^= (((0)) ^ in_hcd__urb_done); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (lv_status_v1_2 > 0) {int64_t lv_status_v2_3 = (0);   } else { s.ret ^= (((in_ret)) ^ in_ret); } urb = in_hcd__curr_urb; if (urb) {int64_t lv_hrsl_v0_4 = in_ext_ret_0; int64_t lv_rcvtog_v0_5 = (lv_hrsl_v0_4 >> MAX3421_HRSL_RCVTOGRD_BIT) & 1; int64_t lv_sndtog_v0_6 = (lv_hrsl_v0_4 >> MAX3421_HRSL_SNDTOGRD_BIT) & 1; int64_t lv_epnum_v0_7 = in_ext_ret_1;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.hcd__curr_urb ^= (((0)) ^ in_hcd__curr_urb); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((1)) ^ in_ret);
  return s;
}
