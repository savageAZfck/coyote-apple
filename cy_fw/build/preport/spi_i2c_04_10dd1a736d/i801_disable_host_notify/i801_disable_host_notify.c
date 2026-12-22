#include <stdint.h>
#define FEATURE_HOST_NOTIFY 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t priv__features;
  int64_t priv__original_slvcmd;
  int64_t priv;
  int64_t ext_ret_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
} St_i801_disable_host_notify;
St_i801_disable_host_notify i801_disable_host_notify(St_i801_disable_host_notify s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_priv__features, int64_t in_priv__original_slvcmd, int64_t in_priv, int64_t in_ext_ret_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (!(in_priv__features & FEATURE_HOST_NOTIFY)) { s.ret ^= (((0)) ^ in_ret); } else { s.mmio_out_0 ^= (((in_priv__original_slvcmd)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  }
  return s;
}
