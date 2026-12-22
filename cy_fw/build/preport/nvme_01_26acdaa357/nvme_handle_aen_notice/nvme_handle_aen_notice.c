#include <stdint.h>
#define CONFIG_NVME_MULTIPATH 0
#define NVME_AER_NOTICE_ANA 0
#define NVME_AER_NOTICE_DISC_CHANGED 0
#define NVME_AER_NOTICE_FW_ACT_STARTING 0
#define NVME_AER_NOTICE_NS_CHANGED 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ctrl__events;
  int64_t ctrl;
  int64_t ctrl__fw_act_work;
  int64_t ctrl__ana_log_buf;
  int64_t ctrl__ana_work;
  int64_t ctrl__aen_result;
  int64_t ctrl__device;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_handle_aen_notice;
St_nvme_handle_aen_notice nvme_handle_aen_notice(St_nvme_handle_aen_notice s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ctrl__events, int64_t in_ctrl, int64_t in_ctrl__fw_act_work, int64_t in_ctrl__ana_log_buf, int64_t in_ctrl__ana_work, int64_t in_ctrl__aen_result, int64_t in_ctrl__device, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t result) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_aer_notice_type_v0_0 = in_ext_ret_0; int64_t lv_requeue_v0_1 = 1;  if (((lv_aer_notice_type_v0_0) == (NVME_AER_NOTICE_NS_CHANGED))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (((lv_aer_notice_type_v0_0) == (NVME_AER_NOTICE_FW_ACT_STARTING))) { if (in_ext_ret_1) {int64_t lv_requeue_v1_2 = (0);  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } #ifdef CONFIG_NVME_MULTIPATH  } else { if (((lv_aer_notice_type_v0_0) == (NVME_AER_NOTICE_ANA))) { if (!in_ctrl__ana_log_buf) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } #endif  } else { if (((lv_aer_notice_type_v0_0) == (NVME_AER_NOTICE_DISC_CHANGED))) { s.ctrl__aen_result ^= (((result)) ^ in_ctrl__aen_result); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } } } s.ret ^= (((lv_requeue_v1_2)) ^ in_ret);
  return s;
}
