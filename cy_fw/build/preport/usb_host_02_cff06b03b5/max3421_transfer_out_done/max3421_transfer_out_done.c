#include <stdint.h>
#define URB_ZERO_PACKET 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t urb__actual_length;
  int64_t hcd__curr_len;
  int64_t urb__transfer_buffer_length;
  int64_t urb__transfer_flags;
  int64_t urb__dev;
  int64_t urb__pipe;
  int64_t ext_ret_0;
} St_max3421_transfer_out_done;
St_max3421_transfer_out_done max3421_transfer_out_done(St_max3421_transfer_out_done s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_urb__actual_length, int64_t in_hcd__curr_len, int64_t in_urb__transfer_buffer_length, int64_t in_urb__transfer_flags, int64_t in_urb__dev, int64_t in_urb__pipe, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; s.urb__actual_length ^= ((((in_urb__actual_length) + (in_hcd__curr_len))) ^ in_urb__actual_length); if (in_urb__actual_length < in_urb__transfer_buffer_length) { s.ret ^= (((0)) ^ in_ret); } else { if (in_urb__transfer_flags & URB_ZERO_PACKET) {int64_t lv_max_packet_v0_0 = in_ext_ret_0;  if (in_hcd__curr_len == lv_max_packet_v0_0) { s.ret ^= (((0)) ^ in_ret); } else { s.ret ^= (((1)) ^ in_ret); } } else { s.ret ^= (((1)) ^ in_ret); } }
  return s;
}
