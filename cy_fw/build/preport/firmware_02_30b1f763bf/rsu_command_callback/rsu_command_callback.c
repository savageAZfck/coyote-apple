#include <stdint.h>
#define SVC_STATUS_ERROR 0
#define SVC_STATUS_NO_SUPPORT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t data__status;
  int64_t client__dev;
  int64_t client__completion;
} St_rsu_command_callback;
St_rsu_command_callback rsu_command_callback(St_rsu_command_callback s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_data__status, int64_t in_client__dev, int64_t in_client__completion) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (in_data__status == (1 << (SVC_STATUS_NO_SUPPORT))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (in_data__status == (1 << (SVC_STATUS_ERROR))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
