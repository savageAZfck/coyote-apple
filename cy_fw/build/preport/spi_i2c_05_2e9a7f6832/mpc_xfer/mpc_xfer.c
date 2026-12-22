#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t adap__dev;
  int64_t msgs;
  int64_t adap__msgs;
  int64_t adap__num_msgs;
  int64_t adap;
  int64_t ext_ret_0;
} St_mpc_xfer;
St_mpc_xfer mpc_xfer(St_mpc_xfer s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_adap__dev, int64_t in_msgs, int64_t in_adap__msgs, int64_t in_adap__num_msgs, int64_t in_adap, int64_t in_ext_ret_0, int64_t num) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_rc_v0_0, ret = num; ;int64_t lv_i_v0_1 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); for(lv_i_v0_1 = 0; lv_i_v0_1 < num; lv_i_v0_1++)
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.adap__msgs ^= (((in_msgs)) ^ in_adap__msgs); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.adap__num_msgs ^= (((num)) ^ in_adap__num_msgs); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);int64_t lv_rc_v1_2 = (in_ext_ret_0);  if (lv_rc_v1_2 < 0) { ret = lv_rc_v1_2;  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.adap__num_msgs ^= (((0)) ^ in_adap__num_msgs); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.adap__msgs ^= (((0)) ^ in_adap__msgs); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((ret)) ^ in_ret);
  return s;
}
