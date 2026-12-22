#include <stdint.h>
#define EMSGSIZE 0
#define MAX3421_FIFO_SIZE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t urb__pipe;
  int64_t urb__transfer_buffer;
  int64_t urb__actual_length;
  int64_t hcd__rev;
  int64_t hcd;
  int64_t hcd__curr_len;
  int64_t urb__dev;
  int64_t hcd__dev;
  int64_t hcd__urb_done;
  int64_t urb__transfer_buffer_length;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
} St_max3421_transfer_out;
St_max3421_transfer_out max3421_transfer_out(St_max3421_transfer_out s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_urb__pipe, int64_t in_urb__transfer_buffer, int64_t in_urb__actual_length, int64_t in_hcd__rev, int64_t in_hcd, int64_t in_hcd__curr_len, int64_t in_urb__dev, int64_t in_hcd__dev, int64_t in_hcd__urb_done, int64_t in_urb__transfer_buffer_length, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t fast_retransmit) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_epnum_v0_0 = in_ext_ret_0; int64_t lv_max_packet_v0_1 = 0;  ; src = in_urb__transfer_buffer + in_urb__actual_length; if (fast_retransmit) { if (in_hcd__rev == 0x12) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((in_ext_ret_1)) ^ in_ret); } else {int64_t lv_max_packet_v1_2 = (in_ext_ret_2);  if (lv_max_packet_v1_2 > MAX3421_FIFO_SIZE) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.hcd__urb_done ^= (((-EMSGSIZE)) ^ in_hcd__urb_done); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((-EMSGSIZE)) ^ in_ret); } else { s.hcd__curr_len ^= (((in_ext_ret_3)) ^ in_hcd__curr_len); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((in_ext_ret_4)) ^ in_ret); } }
  return s;
}
