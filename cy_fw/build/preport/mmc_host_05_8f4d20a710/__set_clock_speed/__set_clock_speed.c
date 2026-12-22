#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ios__clock;
  int64_t buf;
  int64_t vub300__udev;
  int64_t vub300__udev__dev;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St___set_clock_speed;
St___set_clock_speed __set_clock_speed(St___set_clock_speed s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ios__clock, int64_t in_buf, int64_t in_vub300__udev, int64_t in_vub300__udev__dev, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_buf_array_size_v0_0 = 8; int64_t lv_retval_v0_1 = 0; int64_t lv_kHzClock_v0_2 = 0;  if (in_ios__clock >= 48000000) {int64_t lv_kHzClock_v1_3 = (48000);   } else { if (in_ios__clock >= 24000000) {int64_t lv_kHzClock_v2_4 = (24000);   } else { if (in_ios__clock >= 20000000) {int64_t lv_kHzClock_v3_5 = (20000);   } else { if (in_ios__clock >= 15000000) {int64_t lv_kHzClock_v4_6 = (15000);   } else { if (in_ios__clock >= 200000) {int64_t lv_kHzClock_v5_7 = (200);   } else {int64_t lv_kHzClock_v6_8 = (0);   } } } } }int64_t lv_i_v0_9 = 0; int64_t lv_c_v0_10 = lv_kHzClock_v6_8;  for(lv_i_v0_9 = 0; lv_i_v0_9 < lv_buf_array_size_v0_0; lv_i_v0_9++) {
			in_buf[lv_i_v0_9] = lv_c_v0_10;int64_t lv_c_v1_11 = ((lv_c_v0_10) >> (8)); 
		}int64_t lv_retval_v1_12 = (in_ext_ret_1);  if (lv_retval_v1_12 != 8) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
