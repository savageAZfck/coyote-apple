#include <stdint.h>
#define MAX3421_FIFO_SIZE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t hcd;
  int64_t hcd__actual_length;
  int64_t hcd__transfer_buffer_length;
  int64_t hcd__curr_len;
  int64_t ext_ret_0;
} St_max3421_recv_data_available;
St_max3421_recv_data_available max3421_recv_data_available(St_max3421_recv_data_available s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_hcd, int64_t in_hcd__actual_length, int64_t in_hcd__transfer_buffer_length, int64_t in_hcd__curr_len, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_remaining_v0_0 = 0; int64_t lv_transfer_size_v0_1 = 0; int64_t lv_rcvbc_v0_2 = 0; int64_t lv_rcvbc_v1_3 = (in_ext_ret_0);  if (lv_rcvbc_v1_3 > MAX3421_FIFO_SIZE) {int64_t lv_rcvbc_v2_4 = (MAX3421_FIFO_SIZE);   } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_hcd__actual_length >= in_hcd__transfer_buffer_length) {int64_t lv_remaining_v1_5 = (0);   } else {int64_t lv_remaining_v2_6 = (in_hcd__transfer_buffer_length - in_hcd__actual_length);   }int64_t lv_transfer_size_v1_7 = (lv_rcvbc_v2_4);  if (lv_transfer_size_v1_7 > lv_remaining_v2_6) {int64_t lv_transfer_size_v2_8 = (lv_remaining_v2_6);   } else { s.ret ^= (((in_ret)) ^ in_ret); } if (lv_transfer_size_v2_8 > 0) { ; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.hcd__actual_length ^= ((((in_hcd__actual_length) + (lv_transfer_size_v2_8))) ^ in_hcd__actual_length); s.hcd__curr_len ^= (((lv_transfer_size_v2_8)) ^ in_hcd__curr_len); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
