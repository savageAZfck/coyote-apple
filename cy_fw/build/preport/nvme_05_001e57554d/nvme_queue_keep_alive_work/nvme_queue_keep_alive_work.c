#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl;
  int64_t ctrl__ka_last_check_time;
  int64_t ctrl__ka_work;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_queue_keep_alive_work;
St_nvme_queue_keep_alive_work nvme_queue_keep_alive_work(St_nvme_queue_keep_alive_work s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl, int64_t in_ctrl__ka_last_check_time, int64_t in_ctrl__ka_work, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_now_v0_0 = jiffies; int64_t lv_delay_v0_1 = in_ext_ret_0; int64_t lv_ka_next_check_tm_v0_2 = in_ctrl__ka_last_check_time + lv_delay_v0_1;  if (in_ext_ret_1) {int64_t lv_delay_v1_3 = (0);   } else {int64_t lv_delay_v2_4 = (lv_ka_next_check_tm_v0_2 - lv_now_v0_0);   } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
