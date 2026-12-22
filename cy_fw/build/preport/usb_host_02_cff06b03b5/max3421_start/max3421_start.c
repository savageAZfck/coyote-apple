#include <stdint.h>
#define HC_STATE_RUNNING 0
#define MAX3421_RH_RUNNING 0
#define POWER_BUDGET 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t hcd__lock;
  int64_t hcd__rh_state;
  int64_t hcd__ep_list;
  int64_t hcd__power_budget;
  int64_t hcd__state;
  int64_t hcd__uses_new_polling;
} St_max3421_start;
St_max3421_start max3421_start(St_max3421_start s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_hcd__lock, int64_t in_hcd__rh_state, int64_t in_hcd__ep_list, int64_t in_hcd__power_budget, int64_t in_hcd__state, int64_t in_hcd__uses_new_polling) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.hcd__rh_state ^= (((MAX3421_RH_RUNNING)) ^ in_hcd__rh_state); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.hcd__power_budget ^= (((POWER_BUDGET)) ^ in_hcd__power_budget); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.hcd__state ^= (((HC_STATE_RUNNING)) ^ in_hcd__state); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.hcd__uses_new_polling ^= (((1)) ^ in_hcd__uses_new_polling); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret);
  return s;
}
