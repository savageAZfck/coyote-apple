#include <stdint.h>
#define ENODEV 0
#define EPROBE_DEFER 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t mask;
  int64_t device__cap_mask;
  int64_t device__privatecnt;
  int64_t device__dev;
  int64_t device__global_node;
  int64_t ext_ret_0;
} St_*find_candidate;
St_*find_candidate *find_candidate(St_*find_candidate s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_mask, int64_t in_device__cap_mask, int64_t in_device__privatecnt, int64_t in_device__dev, int64_t in_device__global_node, int64_t in_ext_ret_0, int64_t fn) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_err_v0_0 = 0;  if (in_mask) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); in_device__privatecnt++;int64_t lv_err_v1_1 = (in_ext_ret_0);  if (lv_err_v1_1) { if (lv_err_v1_1 == -ENODEV) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } if (--in_device__privatecnt == 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.mask ^= ((((lv_err_v1_1))) ^ in_mask);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((in_mask ? in_mask : (-EPROBE_DEFER))) ^ in_ret);
  return s;
}
