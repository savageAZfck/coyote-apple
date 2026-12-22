#include <stdint.h>
#define NVME_CTRL_CONNECTING 0
#define NVME_CTRL_LIVE 0
#define RQ_END_IO_NONE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t rq__deadline;
  int64_t rq__timeout;
  int64_t rq;
  int64_t rq__device;
  int64_t rq__ka_last_check_time;
  int64_t rq__comp_seen;
  int64_t rq__ka_work;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_keep_alive_end_io;
St_nvme_keep_alive_end_io nvme_keep_alive_end_io(St_nvme_keep_alive_end_io s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_rq__deadline, int64_t in_rq__timeout, int64_t in_rq, int64_t in_rq__device, int64_t in_rq__ka_last_check_time, int64_t in_rq__comp_seen, int64_t in_rq__ka_work, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t status) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_rtt_v0_0 = jiffies - (in_rq__deadline - in_rq__timeout); int64_t lv_delay_v0_1 = in_ext_ret_0;  enum nvme_ctrl_state state = in_ext_ret_1; if (lv_rtt_v0_0 <= lv_delay_v0_1) {int64_t lv_delay_v1_2 = ((lv_delay_v0_1) - (lv_rtt_v0_0));   } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_delay_v2_3 = (0);   } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (status) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((RQ_END_IO_NONE)) ^ in_ret); } else { s.rq__ka_last_check_time ^= (((jiffies)) ^ in_rq__ka_last_check_time); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.rq__comp_seen ^= (((0)) ^ in_rq__comp_seen); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (state == NVME_CTRL_LIVE || state == NVME_CTRL_CONNECTING) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((RQ_END_IO_NONE)) ^ in_ret); }
  return s;
}
