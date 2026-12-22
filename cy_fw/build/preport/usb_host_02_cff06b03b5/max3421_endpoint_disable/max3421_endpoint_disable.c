#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t hcd__lock;
  int64_t ep__hcpriv;
  int64_t ep__ep_list;
  int64_t ep;
  int64_t ext_ret_0;
} St_max3421_endpoint_disable;
St_max3421_endpoint_disable max3421_endpoint_disable(St_max3421_endpoint_disable s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_hcd__lock, int64_t in_ep__hcpriv, int64_t in_ep__ep_list, int64_t in_ep, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_flags_v0_0 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_ep__hcpriv) { ; if (!in_ext_ret_0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ep__hcpriv ^= (((0)) ^ in_ep__hcpriv); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
