#include <stdint.h>
#define MAX3421_HI_RCVDAV_BIT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t urb__pipe;
  int64_t hcd__curr_len;
  int64_t hcd__hien;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_max3421_transfer_in;
St_max3421_transfer_in max3421_transfer_in(St_max3421_transfer_in s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_urb__pipe, int64_t in_hcd__curr_len, int64_t in_hcd__hien, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_epnum_v0_0 = in_ext_ret_0;  s.hcd__curr_len ^= (((0)) ^ in_hcd__curr_len); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.hcd__hien ^= ((((in_hcd__hien) | ((1 << (MAX3421_HI_RCVDAV_BIT))))) ^ in_hcd__hien); s.ret ^= (((in_ext_ret_1)) ^ in_ret);
  return s;
}
