#include <stdint.h>
#define NVME_CTRL_LIVE 0
#define PM_QOS_LATENCY_ANY 0
#define PM_QOS_LATENCY_TOLERANCE_NO_CONSTRAINT 0
#define U64_MAX 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__ps_max_latency_us;
  int64_t dev;
  int64_t ext_ret_0;
} St_nvme_set_latency_tolerance;
St_nvme_set_latency_tolerance nvme_set_latency_tolerance(St_nvme_set_latency_tolerance s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__ps_max_latency_us, int64_t in_dev, int64_t in_ext_ret_0, int64_t val) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_latency_v0_0 = 0;  if (((val) == (PM_QOS_LATENCY_TOLERANCE_NO_CONSTRAINT))) {int64_t lv_latency_v1_1 = (U64_MAX);   } else { if (((val) == (PM_QOS_LATENCY_ANY))) {int64_t lv_latency_v2_2 = (U64_MAX);   } else {int64_t lv_latency_v3_3 = (val);   } } if (in_dev__ps_max_latency_us != lv_latency_v3_3) { s.dev__ps_max_latency_us ^= (((lv_latency_v3_3)) ^ in_dev__ps_max_latency_us); if (in_ext_ret_0 == NVME_CTRL_LIVE) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
